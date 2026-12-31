// Part 31. Conway's Game of Life. `run` computes the next generation and prints it.
#![no_std]
#![no_main]
mod host;

const WIDTH: usize = 40;
const HEIGHT: usize = 20;
type Grid = [[bool; WIDTH]; HEIGHT];

static mut GRID: Grid = [[false; WIDTH]; HEIGHT];

#[unsafe(no_mangle)]
extern "C" fn set(x: usize, y: usize) {
    let grid = unsafe { &mut *&raw mut GRID };
    grid[y][x] = true;
}

/// The edges are connected: the cell left of the first column is in the last column.
fn neighbors(grid: &Grid, x: usize, y: usize) -> u32 {
    let mut count = 0;
    for dy in [HEIGHT - 1, 0, 1] {
        for dx in [WIDTH - 1, 0, 1] {
            if (dx, dy) != (0, 0) {
                count += grid[(y + dy) % HEIGHT][(x + dx) % WIDTH] as u32;
            }
        }
    }
    count
}

#[unsafe(no_mangle)]
extern "C" fn run() {
    let grid = unsafe { &mut *&raw mut GRID };
    let old = *grid;
    for y in 0..HEIGHT {
        let mut line = [b'.'; WIDTH + 1];
        line[WIDTH] = b'\n';
        for x in 0..WIDTH {
            let alive = matches!((neighbors(&old, x, y), old[y][x]), (3, _) | (2, true));
            grid[y][x] = alive;
            if alive {
                line[x] = b'#';
            }
        }
        host::print(&line);
    }
}
