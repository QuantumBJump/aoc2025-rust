advent_of_code::solution!(1);

fn parse_turn(input: &str) -> i32 {
    let mut chs = input.chars();
    let direction = match chs.next().unwrap() {
        'L' => -1,
        'R' => 1,
        _ => unreachable!(),
    };
    let value = chs.collect::<String>().parse::<i32>().unwrap();
    direction * value
}

fn turn(position: i32, turn: i32) -> i32 {
    (position + turn) % 100
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut position: i32 = 50;
    let lines = input.lines();
    let mut zeroes = 0;

    for line in lines {
        let v = parse_turn(line);
        position = turn(position, v);
        if position == 0 {
            zeroes += 1;
        }
    }

    if zeroes != 0 {
        return Some(zeroes);
    }
    None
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
        assert_eq!(result, Some(3));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
