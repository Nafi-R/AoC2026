use std::collections::HashMap;

pub fn part1(_file_lines: impl Iterator<Item = String>) -> Option<i64> {
    let mut count_map: HashMap<i32, i32> = HashMap::new();

    for line in _file_lines {
        let number: i32 = line.parse::<i32>().unwrap();
        count_map.entry(number).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut num_array: Vec<(&i32, &i32)> = count_map.iter().collect();
    num_array.sort_by(|a, b| b.1.cmp(&a.1));

    let a: i64 = *num_array[0].0 as i64;
    let b: i64 = *num_array[1].0 as i64;
    let c: i64 = *num_array[2].0 as i64;

    Some(a * b * c)
}

pub fn part2(_file_lines: impl Iterator<Item = String>) -> Option<i64> {
    let mut count_map: HashMap<i32, i32> = HashMap::new();

    for line in _file_lines {
        let number: i32 = line.parse::<i32>().unwrap();
        count_map.entry(number).and_modify(|x| *x += 1).or_insert(1);
    }

    let mut num_array: Vec<(&i32, &i32)> = count_map.iter().collect();
    num_array.sort_by(|a, b| a.1.cmp(&b.1));

    let a: i64 = *num_array[0].0 as i64;
    let b: i64 = *num_array[1].0 as i64;
    let c: i64 = *num_array[2].0 as i64;

    Some(a * b * c)
}

#[cfg(test)]
mod test {
    use super::*;
    use utils::get_day_lines;
    static DAY_STR: &str = "day1";

    #[ignore]
    #[test]
    fn test_day1_part1_example_input() {
        let file_path = format!("{}{}", DAY_STR, "_test");
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part1(file_lines).unwrap();
        let expected = 4277556;
        assert_eq!(expected, actual);
    }

    #[ignore]
    #[test]
    fn test_day1_part1_full_input() {
        let file_path = format!("{}", DAY_STR);
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part1(file_lines).unwrap();
        let expected = 7644505810277;
        assert_eq!(expected, actual);
    }

    #[ignore]
    #[test]
    fn test_day1_part2_example_input() {
        let file_path = format!("{}{}", DAY_STR, "_test");
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part2(file_lines).unwrap();
        let expected = 3263827;
        assert_eq!(expected, actual);
    }

    #[ignore]
    #[test]
    fn test_day1_part2_full_input() {
        let file_path = format!("{}", DAY_STR);
        let file_lines = get_day_lines(&file_path).unwrap();
        let actual = part2(file_lines).unwrap();
        let expected = 12841228084455;
        assert_eq!(expected, actual);
    }
}
