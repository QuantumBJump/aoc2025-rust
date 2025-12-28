advent_of_code::solution!(2);
use itertools::Itertools;

#[derive(Debug)]
enum Result {
    Below,
    Within,
    Above,
}

fn in_range(input: u64, lower: u64, upper: u64) -> Result {
    if input < lower {
        return Result::Below;
    } else if input > upper {
        return Result::Above;
    }
    Result::Within
}

fn parse_range(input: &str) -> (u64, u64) {
    let mut bounds = input.trim().split("-");
    let lower = bounds.next().unwrap();
    let lower = lower.parse().unwrap();
    let upper = bounds.next().unwrap();
    let upper: u64 = upper.parse().unwrap();
    (lower, upper)
}

fn double_up(input: isize) -> u64 {
    let string_rep = input.to_string();
    let doubled = string_rep.clone() + string_rep.as_str();
    doubled.parse::<u64>().unwrap()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut substring = 1;
    let mut ranges = input
        .split(",")
        .map(|x| {
            let mut split = x.trim().split("-");
            (
                split.next().unwrap().parse::<u64>().unwrap(),
                split.next().unwrap().parse::<u64>().unwrap(),
            )
        })
        .sorted_by(|a, b| a.0.cmp(&b.0));
    let mut total = 0;
    let mut curr_range = ranges.next();
    if let None = curr_range {
        return Some(total);
    }
    let (mut lower, mut upper) = curr_range.unwrap();
    loop {
        let curr_number = double_up(substring);
        // println!("Checking {curr_number} against range {lower}-{upper}");
        match in_range(curr_number, lower, upper) {
            Result::Below => {
                substring += 1;
                continue;
            }
            Result::Above => {
                curr_range = ranges.next();
                if let None = curr_range {
                    return Some(total);
                }
                (lower, upper) = curr_range.unwrap();
                continue;
            }
            Result::Within => {
                // println!("found invalid ID {curr_number}");
                total += curr_number as u64;
                substring += 1;
                continue;
            }
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(1227775554));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
