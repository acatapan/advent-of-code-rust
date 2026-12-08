advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut product: u64 = 0;

    let id_list: Vec<i32> = input.lines().filter_map(|line| line.trim().parse().ok()).collect();
    let mut id_freqs: Vec<(i32, i32)> = Vec::new();
    let mut top_1: (i32, i32) = (id_list[0], 0);
    let mut top_2: (i32, i32) = (id_list[1], 0);
    let mut top_3: (i32, i32) = (id_list[2], 0);

    id_freqs.push((id_list.get(0).copied()?, 0));

    let mut check_id = false;
    for id in id_list.iter() {
        check_id = false;
        for id_freq in id_freqs.iter_mut() {
            if id_freq.0 == *id {
                id_freq.1 += 1;
                check_id = true;
                if id_freq.1 > top_1.1 {
                    if id_freq.0 == top_1.0 {
                        top_1 = *id_freq;
                    }
                    else {
                        top_3 = top_2;
                        top_2 = top_1;
                        top_1 = *id_freq;
                    }
                    continue;
                }
                if id_freq.1 > top_2.1 {
                    if id_freq.0 == top_2.0 {
                        top_2 = *id_freq;
                    }
                    else {
                        top_3 = top_2;
                        top_2 = *id_freq;
                    }
                    continue;
                }
                if id_freq.1 > top_3.1 {
                    top_3 = *id_freq;
                    continue;
                }
            }
        }
        if check_id == false {
            id_freqs.push((*id, 1));
        }
    }

    println!("{} -> {}, {} -> {}, {} -> {}", top_3.0, top_3.1, top_2.0, top_2.1, top_1.0, top_1.1);
    product = (top_3.0 as u64) * (top_2.0 as u64) * (top_1.0 as u64);
    return Some(product);
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut product: u64 = 0;

    let id_list: Vec<i32> = input.lines().filter_map(|line| line.trim().parse().ok()).collect();
    let mut id_freqs: Vec<(i32, i32)> = Vec::new();
    let mut top_1: (i32, i32) = (id_list[0], (id_list.len() as i32));
    let mut top_2: (i32, i32) = (id_list[1], (id_list.len() as i32));
    let mut top_3: (i32, i32) = (id_list[2], (id_list.len() as i32));

    id_freqs.push((id_list.get(0).copied()?, 0));

    let mut check_id = false;
    for id in id_list.iter() {
        check_id = false;
        for id_freq in id_freqs.iter_mut() {
            if id_freq.0 == *id {
                id_freq.1 += 1;
                check_id = true;
                continue;
            }
        }
        if check_id == false {
            id_freqs.push((*id, 1));
        }
    }
    for id_freq in id_freqs.iter_mut() {
        if id_freq.1 < top_1.1 {
            top_3 = top_2;
            top_2 = top_1;
            top_1 = *id_freq;
            continue;
        }
        if id_freq.1 < top_2.1 {
            top_3 = top_2;
            top_2 = *id_freq;
            continue;
        }
        if id_freq.1 < top_3.1 {
            top_3 = *id_freq;
            continue;
        }
    }

    println!("{:?}", id_freqs);
    println!("{} -> {}, {} -> {}, {} -> {}", top_3.0, top_3.1, top_2.0, top_2.1, top_1.0, top_1.1);
    product = (top_3.0 as u64) * (top_2.0 as u64) * (top_1.0 as u64);
    return Some(product);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
