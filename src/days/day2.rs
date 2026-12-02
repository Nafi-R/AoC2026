const COLOR_ORDER: &[u8] = "roygbv".as_bytes();

pub fn part1(_file_lines: impl Iterator<Item = String>) -> Option<i64> {
    let program: String = _file_lines.collect::<Vec<String>>()[0].clone();
    let mut distance: i64 = 0;

    let mut i: usize = 0;
    for letter in program.chars() {
        let mut is_first: bool = true;
        while letter as u8 != COLOR_ORDER[i] || is_first {
            is_first = false;
            i = (i + 1) % COLOR_ORDER.len();
            distance += 1;
        }
    }

    Some(distance)
}

pub fn part2(_file_lines: impl Iterator<Item = String>) -> Option<i64> {
    todo!();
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
