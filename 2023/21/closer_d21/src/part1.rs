use anyhow::Result;

pub fn solve(contents: &str) -> Result<u64> {
    const MAX_STEP: usize = 64;
    let mut maze = contents
        .lines()
        .map(|line| {
            line.chars()
                .map(|c| if c == 'S' { 'O' } else { c })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();

    let height = maze.len();
    let width = maze.get(0).map_or(0, Vec::len);
    let neighbors = |y, x| {
        let mut result = vec![];
        if y < (height - 1) {
            result.push((y + 1, x));
        }
        if x < (width - 1) {
            result.push((y, x + 1));
        }
        if y > 0 {
            result.push((y - 1, x));
        }
        if x > 0 {
            result.push((y, x - 1));
        }
        result
    };

    for _ in 0..MAX_STEP {
        let next = (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| match maze[y][x] {
                        '#' => '#',
                        _ => {
                            if neighbors(y, x).iter().any(|(ny, nx)| maze[*ny][*nx] == 'O') {
                                'O'
                            } else {
                                '.'
                            }
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();
        maze = next;
        // print_maze(&maze);
    }

    let count: usize = maze.iter().map(|row| row.iter().filter(|&&c| c == 'O').count()).sum();

    Ok(count as u64)
}

fn print_maze(maze: &Vec<Vec<char>>) {
    for line in maze {
        let s = line.iter().map(|&c| c).collect::<String>();
        println!("{s}");
    }
}
