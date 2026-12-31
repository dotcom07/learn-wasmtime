//! Part 2: reads the parts of a `.wasm` file that we need to run a function.

use crate::Result;

/// The byte that means `i32` in a function type.
pub const I32: u8 = 0x7f;

/// The part of the file that we haven't read yet.
struct BinaryReader<'a>(&'a [u8]);

impl<'a> BinaryReader<'a> {
    /// Reads the next `size` bytes.
    fn read_bytes(&mut self, size: usize) -> Result<&'a [u8]> {
        let (bytes, rest) = self.0.split_at_checked(size).ok_or("unexpected end")?;
        self.0 = rest;
        Ok(bytes)
    }

    fn read_u8(&mut self) -> Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    /// Reads a number encoded in LEB128.
    fn read_var_u32(&mut self) -> Result<u32> {
        let mut value = 0;
        for shift in [0, 7, 14, 21, 28] {
            let byte = self.read_u8()?;
            value |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Ok(value.try_into()?);
            }
        }
        Err("number too long".into())
    }

    /// Reads a size, and returns a new reader for that many bytes of content.
    fn read_reader(&mut self) -> Result<Self> {
        let size = self.read_var_u32()? as usize;
        Ok(BinaryReader(self.read_bytes(size)?))
    }

    /// Reads the number of items, and then the items.
    fn read_iter<T>(&mut self, item: impl Fn(&mut Self) -> Result<T>) -> Result<Vec<T>> {
        (0..self.read_var_u32()?).map(|_| item(self)).collect()
    }

    /// Reads a size, and then a string of that many bytes.
    fn read_string(&mut self) -> Result<&'a str> {
        Ok(str::from_utf8(self.read_reader()?.0)?)
    }
}

#[derive(Default)]
pub struct WasmFile<'a> {
    /// The parameters and results of each function type.
    types: Vec<(&'a [u8], &'a [u8])>,
    /// For each function, the number of its type.
    functions: Vec<u32>,
    /// The name, the kind, and the number of each export.
    exports: Vec<(&'a str, u8, u32)>,
    /// The Wasm code of each function.
    bodies: Vec<&'a [u8]>,
}

pub struct Function<'a> {
    pub params: &'a [u8],
    pub results: &'a [u8],
    pub body: &'a [u8],
}

impl<'a> WasmFile<'a> {
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        let mut file = BinaryReader(bytes);
        if file.read_bytes(8)? != b"\0asm\x01\0\0\0" {
            return Err("not a Wasm file".into());
        }
        let mut wasm = WasmFile::default();
        while !file.0.is_empty() {
            let id = file.read_u8()?;
            let mut section = file.read_reader()?;
            match id {
                1 => wasm.types = section.read_iter(function_type)?,
                // Imported functions are not supported yet.
                2 => return Err("imports are not supported yet".into()),
                3 => wasm.functions = section.read_iter(BinaryReader::read_var_u32)?,
                7 => {
                    wasm.exports = section
                        .read_iter(|r| Ok((r.read_string()?, r.read_u8()?, r.read_var_u32()?)))?
                }
                10 => wasm.bodies = section.read_iter(|r| Ok(r.read_reader()?.0))?,
                _ => {} // Skip the sections that we don't need.
            }
        }
        Ok(wasm)
    }

    pub fn find(&self, name: &str) -> Option<Function<'a>> {
        // 1. Export section: find the number of the function. Kind 0 is a function.
        let mut exports = self.exports.iter();
        let &(_, _, number) = exports.find(|e| e.0 == name && e.1 == 0)?;
        let number = number as usize;
        // 2. Function section and type section: find its parameters and results.
        let (params, results) = *self.types.get(*self.functions.get(number)? as usize)?;
        // 3. Code section: find its Wasm code.
        let body = self.bodies.get(number)?;
        Some(Function {
            params,
            results,
            body,
        })
    }
}

/// shortcut: reads types of one byte only, which covers i32, i64, f32, and f64.
/// Upgrade when a program uses reference types.
fn function_type<'a>(r: &mut BinaryReader<'a>) -> Result<(&'a [u8], &'a [u8])> {
    if r.read_u8()? != 0x60 {
        return Err("not a function type".into());
    }
    Ok((r.read_reader()?.0, r.read_reader()?.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `add.rs` from the post, compiled by rustc 1.99 with `-O -C strip=symbols`.
    const ADD: &[u8] = b"\0asm\x01\0\0\0\x01\x07\x01\x60\x02\x7f\x7f\x01\x7f\x03\x02\x01\0\
        \x04\x05\x01\x70\x01\x01\x01\x05\x03\x01\0\x10\x07\x10\x02\x06memory\x02\0\x03add\0\0\
        \x0a\x09\x01\x07\0\x20\x01\x20\0\x6a\x0b";

    #[test]
    fn finds_add() {
        let file = WasmFile::parse(ADD).unwrap();
        let add = file.find("add").unwrap();
        assert_eq!((add.params, add.results), (&[I32, I32][..], &[I32][..]));
        assert_eq!(add.body, [0, 0x20, 1, 0x20, 0, 0x6a, 0x0b]);
        assert!(file.find("sub").is_none());
        assert!(file.find("memory").is_none(), "a memory is not a function");
    }

    #[test]
    fn broken_files_never_panic() {
        // A file that ends between two sections is still a valid file, but it has no `add`.
        for len in 0..ADD.len() {
            assert!(WasmFile::parse(&ADD[..len]).map_or(true, |f| f.find("add").is_none()));
        }
        for i in 0..ADD.len() {
            for value in 0..=255 {
                let mut bytes = ADD.to_vec();
                bytes[i] = value;
                let _ = WasmFile::parse(&bytes).map(|f| f.find("add").map(|a| a.body.len()));
            }
        }
    }

    #[test]
    fn reads_var_u32() {
        let read = |bytes| BinaryReader(bytes).read_var_u32().ok();
        assert_eq!(read(&[0x3e]), Some(62));
        assert_eq!(read(&[0xac, 0x02]), Some(300));
        assert_eq!(read(&[0xff, 0xff, 0xff, 0xff, 0x0f]), Some(u32::MAX));
        assert_eq!(
            read(&[0xff, 0xff, 0xff, 0xff, 0x1f]),
            None,
            "does not fit in u32"
        );
        assert_eq!(read(&[0x80]), None);
        assert_eq!(read(&[0xff; 6]), None);
    }
}
