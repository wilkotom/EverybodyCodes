use std::{collections::HashSet, error::Error};

use aochelpers::get_everybodycodes_input;

fn main() -> Result<(), Box<dyn Error>>{
    let p1_data = parse_data(&get_everybodycodes_input(1, 4, 1)?);
    println!("Part 1: {}", part1(&p1_data));
    let p2_data = parse_data(&get_everybodycodes_input(1, 4, 2)?);
    println!("Part 2: {}", part2(&p2_data));
    let p3_data = parse_data(&get_everybodycodes_input(1, 4, 3)?);
    println!("Part 3: {}", part3(&p3_data));

    Ok(())
}

#[derive(Debug)]
struct Interval {
    start: i32,
    end: i32
}

impl Interval {
    fn contains(&self, value: &i32) -> bool {
        *value >= self.start && *value <= self.end
    }
    fn overlaps(&self, other: &Interval) -> bool {
        (self.contains(&other.start) && !self.contains(&other.end) ) ||
        (!self.contains(&other.start) && self.contains(&other.end))
    }

}

fn part1_seq(nums: &[i32]) -> i32 {
    let mut visited = HashSet::new();
    let mut current_position = 0;
    for num in nums.iter() {
        let next = current_position - num;
        if next <= 0 || visited.contains(&next) {
            current_position += num;
        } else {
            current_position = next;
        }
        visited.insert(current_position);
    }

    current_position
}

fn part2_seq(nums: &[i32]) -> i32 {
    let mut visited = HashSet::new();
    let mut current_position = 0;
    for num in nums.iter() {
        let next = current_position - num;
        if next <= 0 || visited.contains(&next) {
            current_position += num;
            while visited.contains(&current_position) {
                current_position +=1;
            }
        } else {
            current_position = next;
        }
        visited.insert(current_position);
    }
    current_position
}

fn part3_seq(nums: &[i32]) -> i32 {
    let mut intervals: [Vec<Interval>; 2] = [Vec::new(), Vec::new()];
    let mut steps_taken = 0;
    let mut visited = HashSet::from([0]);
    let mut current_position = 0;
    for num in nums.iter() {
        let mut next = current_position - num;
        let mut valid_backwards_move = false;
        let contained = intervals[steps_taken % 2].iter().any(|i| i.overlaps(&Interval { start: next, end: current_position }) ) ;
        if next > 0 && ! contained  && ! visited.contains(&next){
            valid_backwards_move = true;
        } 
        if !valid_backwards_move {
            next = current_position + num;
            if intervals[steps_taken % 2].iter().any(|i| i.contains(&current_position) && i.end < next) {
                continue;
            }
            'outer: while visited.contains(&next) || intervals[steps_taken % 2].iter().any(|i| !i.contains(&current_position) && i.contains(&next)){
                next +=1;
                for interval in intervals[steps_taken % 2].iter() {
                    if !interval.contains(&current_position) && interval.contains(&next) {
                        next = interval.end +1;
                        continue 'outer;
                    }
                }
            }
        }

        let interval = Interval{start: current_position.min(next), end: current_position.max(next)};
        if valid_backwards_move || intervals[steps_taken %2].iter().all(|i| ! i.overlaps(&interval))  {
            visited.insert(current_position);
            intervals[steps_taken %2].push(interval);
            current_position = next;
            steps_taken +=1;
        } 
    }
    current_position
}


fn part1(lines: &[Vec<i32>]) -> i32 {
    lines.iter().map(|l| part1_seq(&l)).sum()
}

fn part2(lines: &[Vec<i32>]) -> i32 {
    lines.iter().map(|l| part2_seq(&l)).sum()
}

fn part3(lines: &[Vec<i32>]) -> i32 {
    lines.iter().map(|l| part3_seq(&l)).sum()
}

fn parse_data(in_data: &str) -> Vec<Vec<i32>> {
    let mut lines = Vec::new();
    for line in in_data.lines() {
        lines.push(line.split(",").map(|v| v.parse().expect("Cannot parse line")).collect())
    }
    lines
}

#[cfg(test)]
mod test {

    use super::*;
    #[test]
    fn test_p1_seq() {
        assert_eq!(part1_seq(&[1,2,3,4,5,6,7,8,9]), 21);
        assert_eq!(part1_seq(&[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30]), 45)

    }


    #[test]
    fn test_p1() {
        assert_eq!(part1(&[vec![1,1,1,1,1],vec![5,1,2,3,4,5,1,2,3,4],vec![2,1,1,2,1,1,2,1,1,2,1,1], vec![5,1,2,1,2,7,1,2,1,2,7,1,2,1,2]]), 34);

    }

    #[test]
    fn test_p2() {
        assert_eq!(part2(&[vec![1,1,1,1,1],vec![5,1,2,3,4,5,1,2,3,4],vec![2,1,1,2,1,1,2,1,1,2,1,1], vec![5,1,2,1,2,7,1,2,1,2,7,1,2,1,2]]), 43);

    }


    #[test]
    fn test_p3() {
        assert_eq!(part3(&[vec![1,1,1,1,1],vec![5,1,2,3,4,5,1,2,3,4],vec![2,1,1,2,1,1,2,1,1,2,1,1], vec![5,1,2,1,2,7,1,2,1,2,7,1,2,1,2]]), 27);
        assert_eq!(part3(&[vec![5,3,1,1],vec![5,3,1,1,5,1,1,3,4,8,1,1],vec![5,3,1,1,5,1,1,3,4,8,2,1], vec![10,9,9,8,8,7,7,6,6,5,5,4,4,3,3,2,2,1]]), 35);

    }

    #[test]
    fn test_p3_examples() {
        for (input, expected) in [
            (vec![1,1,1,1,1], 5),
            (vec![5,1,2,3,4,5,1,2,3,4], 20),
            (vec![2,1,1,2,1,1,2,1,1,2,1,1], 1),
            (vec![5,1,2,1,2,7,1,2,1,2,7,1,2,1,2], 1),
            (vec![5,3,1,1], 6),
            (vec![5,3,1,1,5,1,1,3,4,8,1,1], 17),
            (vec![5,3,1,1,5,1,1,3,4,8,2,1], 7),
            (vec![10,9,9,8,8,7,7,6,6,5,5,4,4,3,3,2,2,1], 5)
        ] {
            assert_eq!(part3_seq(&input), expected);
        }
    }
}