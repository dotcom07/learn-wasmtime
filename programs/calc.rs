// Part 30. Reads one expression, such as `(1 + 2) * 3`, and prints the result.
// Invalid input and division by zero trap, and the host must survive them.
#![no_std]
#![no_main]
mod host;

struct Parser<'a> {
    text: &'a [u8],
    at: usize,
}

impl Parser<'_> {
    /// The next character that is not a space, or 0 at the end.
    fn peek(&mut self) -> u8 {
        while self.text.get(self.at) == Some(&b' ') {
            self.at += 1;
        }
        self.text.get(self.at).copied().unwrap_or(0)
    }

    fn eat(&mut self, c: u8) -> bool {
        let found = self.peek() == c;
        self.at += found as usize;
        found
    }

    fn sum(&mut self) -> i32 {
        let mut value = self.product();
        loop {
            if self.eat(b'+') {
                value = value.wrapping_add(self.product());
            } else if self.eat(b'-') {
                value = value.wrapping_sub(self.product());
            } else {
                return value;
            }
        }
    }

    fn product(&mut self) -> i32 {
        let mut value = self.number();
        loop {
            if self.eat(b'*') {
                value = value.wrapping_mul(self.number());
            } else if self.eat(b'/') {
                value /= self.number();
            } else {
                return value;
            }
        }
    }

    fn number(&mut self) -> i32 {
        if self.eat(b'(') {
            let value = self.sum();
            assert!(self.eat(b')'));
            return value;
        }
        assert!(self.peek().is_ascii_digit());
        let mut value = 0i32;
        while let Some(c @ b'0'..=b'9') = self.text.get(self.at) {
            value = value.wrapping_mul(10).wrapping_add((c - b'0') as i32);
            self.at += 1;
        }
        value
    }
}

fn print_number(value: i32) {
    let mut text = [0; 12];
    let mut at = text.len() - 1;
    text[at] = b'\n';
    let mut rest = value.unsigned_abs();
    loop {
        at -= 1;
        text[at] = b'0' + (rest % 10) as u8;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    if value < 0 {
        at -= 1;
        text[at] = b'-';
    }
    host::print(&text[at..]);
}

#[unsafe(no_mangle)]
extern "C" fn run() {
    let mut buffer = [0; 256];
    let text = host::read(&mut buffer);
    let mut parser = Parser { text, at: 0 };
    let value = parser.sum();
    assert!(parser.peek() == 0);
    print_number(value);
}
