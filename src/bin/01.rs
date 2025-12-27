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

fn turn_with_zeroes(mut position: i32, turn: i32) -> (i32, i32) {
    if turn == 0 {
        return (position, 0);
    }
    let mut was_zero = position == 0;
    // println!("turning {position} by {turn}");
    position += turn;
    let mut zeroes = 0;
    loop {
        match position {
            0 => {
                // println!("{position} is correct");
                // println!("adding one");
                zeroes += 1;
                break;
            }
            (1..100) => {
                // println!("{position} is correct");
                break;
            }
            (..0) => {
                // println!("{position} is less than 0, adding");
                position = position + 100;
                if !was_zero {
                    // println!("adding one");
                    zeroes += 1;
                } else {
                    was_zero = false;
                }
            }
            100 => {
                // println!("{position} is too high, subtracting");
                position -= 100;
                // println!("adding one");
                zeroes += 1;
                break;
            }
            (101..) => {
                // println!("{position} is greater than 100, subtracting");
                position = position - 100;
                // println!("adding one");
                zeroes += 1;
            }
        }
    }
    // println!();
    return (position, zeroes);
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
    let lines = input.lines();
    let mut zeroes = 0;
    let mut position: i32 = 50;

    for line in lines {
        let v = parse_turn(line);
        let (new_position, more_zeroes) = turn_with_zeroes(position, v);
        position = new_position;
        zeroes += more_zeroes;
    }

    if zeroes != 0 {
        return Some(zeroes as u64);
    }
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
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_left_then_right() {
        let result = part_two("L50\nR50");
        assert_eq!(result, Some(1))
    }

    #[test]
    fn test_right_then_left() {
        let result = part_two("R50\nL50");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_100_right() {
        let result = part_two("R100");
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_200_right() {
        let result = part_two("R50\nR100\nL50");
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_turn() {
        let (result, zeroes) = turn_with_zeroes(50, 50);
        assert_eq!(result, 0);
        assert_eq!(zeroes, 1);

        let (result, zeroes) = turn_with_zeroes(0, 0);
        assert_eq!(result, 0);
        assert_eq!(zeroes, 0);
    }

    #[test]
    fn test_turn_times_ten() {
        let (result, zeroes) = turn_with_zeroes(50, 1000);
        assert_eq!(result, 50);
        assert_eq!(zeroes, 10);
    }

    #[test]
    fn test_turn_times_three() {
        let (result, zeroes) = turn_with_zeroes(50, 50);
        assert_eq!(result, 0);
        assert_eq!(zeroes, 1);
    }
}
