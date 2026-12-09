advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let mut num_squares: u64 = 0;

    let forest: Vec<&str> = input.lines().map(str::trim).collect();

    let size_x = forest[0].len();
    let size_y = forest.len();

    let mut forest_map: Vec<Vec<char>> = vec![vec!['.'; size_x]; size_y];

    let mut x = 0;
    let mut y = 0;
    for forest_row in forest {
        let trees: Vec<char> = forest_row.chars().collect();

        x = 0;
        for tree in trees {
            forest_map[y][x] = tree;
            x += 1;
        }
        y += 1;
    }

    let mut max_size = 0;
    if size_x < size_y {
        max_size = size_x;
    }
    else {
        max_size = size_y;
    }

    for side in 2..= max_size {
        for y in 0..= size_y - side {
            for x in 0..= size_x - side {
                if forest_map[y][x] == '#' && 
                   forest_map[y][x + side - 1] == '#' &&
                   forest_map[y + side - 1][x] == '#' &&
                   forest_map[y + side - 1][x + side - 1] == '#'
                {
                    num_squares += 1;
                }
            }
        }
    }

    // Print Forest Map
    /*
    for row in &forest_map {
        println!("{:?}", row);
    }
    */

    return Some(num_squares);
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut num_squares: u64 = 0;

    let forest: Vec<&str> = input.lines().map(str::trim).collect();

    let size_x = forest[0].len();
    let size_y = forest.len();

    let mut forest_map: Vec<Vec<char>> = vec![vec!['.'; size_x]; size_y];

    let mut x = 0;
    let mut y = 0;
    for forest_row in forest {
        let trees: Vec<char> = forest_row.chars().collect();

        x = 0;
        for tree in trees {
            forest_map[y][x] = tree;
            x += 1;
        }
        y += 1;
    }

    let mut max_size = 0;
    if size_x < size_y {
        max_size = size_x;
    }
    else {
        max_size = size_y;
    }

    for side in 2..= max_size {
        for y in 0..size_y {
            for x in 0..size_x {
                if x + side - 1 < size_x &&
                   y + side - 1 < size_y
                {
                    if forest_map[y][x] == '#' && 
                    forest_map[y][x + side - 1] == '#' &&
                    forest_map[y + side - 1][x] == '#' &&
                    forest_map[y + side - 1][x + side - 1] == '#'
                    {
                        num_squares += 1;
                    }
                }

                for side_x in 1..side {
                    if (x as i32) - (side as i32) + (side_x as i32) < 0 || 
                       x + side_x >= size_x ||
                       (x as i32) - (side as i32) + (2 * (side_x as i32)) >= (size_x as i32) ||
                       (x as i32) - (side as i32) + (2 * (side_x as i32)) < 0 ||
                       y + side >= size_y
                    {
                        continue;
                    }
                    if forest_map[y][x] == '#' && 
                    forest_map[y + side - side_x][x + side_x] == '#' &&
                    forest_map[y + side][((x as i32) - (side as i32) + ((2 * (side_x as i32)) as i32)) as usize] == '#' &&
                    forest_map[y + side_x][((x as i32) - (side as i32) + (side_x as i32)) as usize] == '#'
                    {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    return Some(num_squares);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(196));
    }
}
