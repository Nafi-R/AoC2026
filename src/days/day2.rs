use std::collections::HashMap;
use std::sync::LazyLock;

const COLOR_ORDER: &[u8] = b"roygbv";
const COLOR_POSITION: LazyLock<HashMap<u8, usize>> = LazyLock::new(|| {
    HashMap::from([
        (b'r', 0),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ])
});

fn get_distance_and_pos(character: u8, current_pos: usize) -> (i32, usize) {
    let target_pos = COLOR_POSITION[&character];
    let distance: i32;

    if current_pos < target_pos {
        distance = target_pos as i32 - current_pos as i32;
    } else if current_pos > target_pos {
        distance = target_pos as i32 + (COLOR_ORDER.len() as i32 - current_pos as i32)
    } else {
        distance = COLOR_ORDER.len() as i32;
    }

    return (distance, COLOR_POSITION[&character]);
}

pub fn part1(_file_lines: impl Iterator<Item = String>) -> Option<i64> {
    let program: String = _file_lines.collect::<Vec<String>>()[0].clone();
    let mut distance: i64 = 0;
    let mut i: usize = 0;

    for letter in program.chars() {
        let (distance_moved, new_pos) = get_distance_and_pos(letter as u8, i);
        i = new_pos;
        distance += distance_moved as i64;
    }

    Some(distance)
}

pub fn part2(_file_lines: impl Iterator<Item = String>) -> Option<i64> {
    let program: Vec<u8> = _file_lines.collect::<Vec<String>>()[0].clone().into_bytes();
    let mut total_distance: i64 = 0;
    let mut i: usize = 0;

    let mut counts: HashMap<u8, i32> = HashMap::new();

    for letter in program {
        counts.entry(letter).and_modify(|x| *x += 1).or_insert(1);
    }

    while counts.values().any(|&x| x > 0) {
        let mut max_char: u8 = 0;
        let mut max_distance = 0;
        let mut new_pos = 0;
        for (letter, count) in counts.iter() {
            if count <= &0 {
                continue;
            }

            let (distance, pos) = get_distance_and_pos(*letter, i);
            if distance > max_distance {
                max_distance = distance;
                max_char = *letter;
                new_pos = pos;
            }
        }
        total_distance += max_distance as i64;
        i = new_pos;
        counts.entry(max_char).and_modify(|x| *x -= 1);
    }

    Some(total_distance)
}

#[cfg(test)]
mod test {
    use super::*;
    use utils::get_day_lines;
    static DAY_STR: &str = "day2";

    #[ignore]
    #[test]
    fn test_day2_part1_example_input() {
        let file_path = format!("{}{}", DAY_STR, "_test");
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part1(file_lines).unwrap();
        let expected = 4277556;
        assert_eq!(expected, actual);
    }

    #[ignore]
    #[test]
    fn test_day2_part1_full_input() {
        let file_path = format!("{}", DAY_STR);
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part1(file_lines).unwrap();
        let expected = 7644505810277;
        assert_eq!(expected, actual);
    }

    #[ignore]
    #[test]
    fn test_day2_part2_example_input() {
        let file_path = format!("{}{}", DAY_STR, "_test");
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part2(file_lines).unwrap();
        let expected = 3263827;
        assert_eq!(expected, actual);
    }

    #[ignore]
    #[test]
    fn test_day2_part2_full_input() {
        let file_path = format!("{}", DAY_STR);
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part2(file_lines).unwrap();
        let expected = 12841228084455;
        assert_eq!(expected, actual);
    }
}
