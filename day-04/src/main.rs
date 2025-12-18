#![warn(clippy::pedantic)]

static INPUT: &str = include_str!("input.txt");

type Grid = Vec<Vec<Block>>;

fn main() {
    let grid = parse(INPUT);
    let mut count = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, _block) in row.iter().enumerate() {
            if check_block(&grid, (x, y), 4) {
                count += 1;
            }
        }
    }
    println!("p1: {count}");

    let mut grid = grid;
    let mut count = 0;

    let max_y = grid.len();
    let max_x = grid[0].len();

    loop {
        let mut count_add = 0;
        for y in 0..max_y {
            for x in 0..max_x {
                if check_block(&grid, (x, y), 4) {
                    count_add += 1;
                    grid[y][x] = Block::Empty;
                }
            }
        }

        if count_add == 0 {
            break;
        }

        count += count_add;
    }
    println!("p2: {count}");
}

fn parse(s: &str) -> Grid {
    s.lines()
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    '.' => Block::Empty,
                    '@' => Block::Full,
                    _ => unreachable!(),
                })
                .collect()
        })
        .collect()
}

fn check_block(g: &Grid, (x, y): (usize, usize), limit: usize) -> bool {
    if matches!(g[y][x], Block::Empty) {
        return false;
    }

    let max_y = g.len() - 1;
    let max_x = g[0].len() - 1;

    let mut coord_check = Vec::new();
    if y == 0 {
        // top row
        if x == 0 {
            // top left corner
            coord_check.push(g[y][x + 1]); // east

            coord_check.push(g[y + 1][x]); // south
            coord_check.push(g[y + 1][x + 1]); // southeast
        } else if x == max_x {
            // top right corner
            coord_check.push(g[y][x - 1]); // west

            coord_check.push(g[y + 1][x]); // south
            coord_check.push(g[y + 1][x - 1]); // southwest
        } else {
            // top row
            coord_check.push(g[y][x + 1]); // east
            coord_check.push(g[y][x - 1]); // west

            coord_check.push(g[y + 1][x]); // south
            coord_check.push(g[y + 1][x + 1]); // southeast

            coord_check.push(g[y + 1][x - 1]); // southwest
        }
    } else if y == max_y {
        // bottom row
        if x == 0 {
            // bottom left corner
            coord_check.push(g[y][x + 1]); // west

            coord_check.push(g[y - 1][x]); // north
            coord_check.push(g[y - 1][x + 1]); // northwest
        } else if x == max_x {
            // bottom right corner
            coord_check.push(g[y][x - 1]); // east

            coord_check.push(g[y - 1][x]); // north
            coord_check.push(g[y - 1][x - 1]); // northeast
        } else {
            // bottom row
            coord_check.push(g[y][x + 1]); // east
            coord_check.push(g[y][x - 1]); // west

            coord_check.push(g[y - 1][x]); // north
            coord_check.push(g[y - 1][x + 1]); // northeast
            coord_check.push(g[y - 1][x - 1]); // northwest
        }
    } else if x == 0 {
        // left row
        coord_check.push(g[y][x + 1]); // east

        coord_check.push(g[y - 1][x]); // north
        coord_check.push(g[y - 1][x + 1]); // northeast

        coord_check.push(g[y + 1][x]); // south
        coord_check.push(g[y + 1][x + 1]); // southeast
    } else if x == max_x {
        // right row
        coord_check.push(g[y][x - 1]); // west

        coord_check.push(g[y - 1][x]); // north
        coord_check.push(g[y - 1][x - 1]); // northwest

        coord_check.push(g[y + 1][x]); // south
        coord_check.push(g[y + 1][x - 1]); // southwest
    } else {
        // interior
        coord_check.push(g[y][x + 1]); // east
        coord_check.push(g[y][x - 1]); // west

        coord_check.push(g[y - 1][x]); // north
        coord_check.push(g[y - 1][x + 1]); // northeast
        coord_check.push(g[y - 1][x - 1]); // northwest

        coord_check.push(g[y + 1][x]); // south
        coord_check.push(g[y + 1][x + 1]); // southeast
        coord_check.push(g[y + 1][x - 1]); // southwest
    }

    coord_check.iter().filter(|block| matches!(block, Block::Full)).count() < limit
}

#[derive(Debug, Clone, Copy)]
enum Block {
    Empty,
    Full,
}

#[cfg(test)]
mod tests {
    use super::*;

    static INPUT: &str = include_str!("input-sample.txt");

    #[test]
    fn test_sample_input_p1() {
        let grid = parse(INPUT);
        let mut count = 0;
        let mut visual = Vec::new();
        for (y, row) in grid.iter().enumerate() {
            let mut viz_row = Vec::new();
            for (x, block) in row.iter().enumerate() {
                if check_block(&grid, (x, y), 4) {
                    count += 1;
                    viz_row.push('x');
                } else {
                    viz_row.push(if matches!(block, Block::Full) { '@' } else { '.' });
                }
            }
            visual.push(viz_row);
        }

        for row in visual {
            for item in row {
                print!("{item} ");
            }
            println!();
        }
        assert_eq!(count, 13);
    }

    #[test]
    fn test_sample_input_p2() {
        let mut grid = parse(INPUT);
        let mut count = 0;

        let max_y = grid.len();
        let max_x = grid[0].len();

        loop {
            let mut count_add = 0;
            for y in 0..max_y {
                for x in 0..max_x {
                    if check_block(&grid, (x, y), 4) {
                        count_add += 1;
                        grid[y][x] = Block::Empty;
                    }
                }
            }

            if count_add == 0 {
                break;
            }

            count += count_add;
        }

        assert_eq!(count, 43);
    }
}
