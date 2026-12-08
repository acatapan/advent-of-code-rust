advent_of_code::solution!(2);

use std::collections::HashMap;

pub fn part_one(input: &str) -> Option<u64> {
    let mut distance: u64 = 0;

    let mut waypoint_map: HashMap<char, i32> = HashMap::new();
    waypoint_map.insert('r', 1);
    waypoint_map.insert('o', 2);
    waypoint_map.insert('y', 3);
    waypoint_map.insert('g', 4);
    waypoint_map.insert('b', 5);
    waypoint_map.insert('v', 6);

    let program_list: Vec<char> = input.trim().chars().collect();
    let mut current_pos: i32 = 1;

    for program in program_list.iter() {
        let program_val: i32 = waypoint_map.get(program).copied().unwrap_or(0);

        if program_val > current_pos {
            distance += (program_val as u64) - (current_pos as u64);
        }
        else {
            distance += 6 + (program_val as u64) - (current_pos as u64);
        }
        current_pos = program_val;
    }

    println!("Distance: {}", distance);

    return Some(distance);
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut distance: u64 = 0;

    let mut waypoint_map: HashMap<char, i32> = HashMap::new();
    waypoint_map.insert('r', 0);
    waypoint_map.insert('o', 0);
    waypoint_map.insert('y', 0);
    waypoint_map.insert('g', 0);
    waypoint_map.insert('b', 0);
    waypoint_map.insert('v', 0);

    let program_list: Vec<char> = input.trim().chars().collect();
    for &program in program_list.iter() {
        let program_val: i32 = waypoint_map.get(&program).copied().unwrap_or(0);
        waypoint_map.insert(program, program_val + 1);
    }

    let mut current_pos: i32 = 1;

    let waypoint_num = waypoint_map.get(&'r').copied().unwrap_or(0);
    if waypoint_num > 0 {
        distance += (waypoint_num as u64) * 6;
        current_pos = 1;
    }

    let waypoint_num = waypoint_map.get(&'v').copied().unwrap_or(0);
    if waypoint_num > 0 {
        if current_pos < 6 {
            distance += 6 - (current_pos as u64);
        }
        else {
            distance += 6 + 6 - (current_pos as u64);
        }
        current_pos = 6;
        distance += ((waypoint_num as u64) - 1) * 6;
    }

    let waypoint_num = waypoint_map.get(&'b').copied().unwrap_or(0);
    if waypoint_num > 0 {
        if current_pos < 5 {
            distance += 5 - (current_pos as u64);
        }
        else {
            distance += 6 + 5 - (current_pos as u64);
        }
        current_pos = 5;
        distance += ((waypoint_num as u64) - 1) * 6;
    }

    let waypoint_num = waypoint_map.get(&'g').copied().unwrap_or(0);
    if waypoint_num > 0 {
        if current_pos < 4 {
            distance += 4 - (current_pos as u64);
        }
        else {
            distance += 6 + 4 - (current_pos as u64);
        }
        current_pos = 4;
        distance += ((waypoint_num as u64) - 1) * 6;
    }

    let waypoint_num = waypoint_map.get(&'y').copied().unwrap_or(0);
    if waypoint_num > 0 {
        if current_pos < 3 {
            distance += 3 - (current_pos as u64);
        }
        else {
            distance += 6 + 3 - (current_pos as u64);
        }
        current_pos = 3;
        distance += ((waypoint_num as u64) - 1) * 6;
    }

    let waypoint_num = waypoint_map.get(&'o').copied().unwrap_or(0);
    if waypoint_num > 0 {
        if current_pos < 2 {
            distance += 2 - (current_pos as u64);
        }
        else {
            distance += 6 + 2 - (current_pos as u64);
        }
        current_pos = 2;
        distance += ((waypoint_num as u64) - 1) * 6;
    }

    println!("Distance: {}", distance);

    return Some(distance);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
