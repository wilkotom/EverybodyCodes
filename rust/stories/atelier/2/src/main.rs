use std::{collections::{HashMap, HashSet, VecDeque}, error::Error};

use aochelpers::{Coordinate, get_everybodycodes_input};

#[derive(PartialEq, Eq, Debug)]
struct LaunchPlan {
    start: Coordinate<i32>,
    beacons: HashMap<char, Coordinate<i32>>,
    moves: Vec<char>
}

fn main() -> Result<(), Box<dyn Error>>{
    let p1_data = parse_data(&get_everybodycodes_input(2, 4, 1)?)?;
    println!("Part 1: {}", part1(&p1_data));
    let p2_data = parse_data(&get_everybodycodes_input(2, 4, 2)?)?;
    println!("Part 2: {}", part2(&p2_data));
    let p3_data = parse_data(&get_everybodycodes_input(2, 4, 3)?)?;
    println!("Part 3: {}", part3(&p3_data));

    Ok(())
}

fn part1(launch_plan: &LaunchPlan) -> usize {
    let mut visited = HashSet::new();
    let mut pos = launch_plan.start;
    for next_beacon in launch_plan.moves.iter() {
        visited.insert(pos);
        let next_point = launch_plan.beacons.get(next_beacon).unwrap();
        pos = Coordinate { x: (pos. x + next_point.x)  / 2, y: (pos.y + next_point.y) / 2 };
    }
    visited.insert(pos);
    visited.len()
}

fn part2(launch_plan: &LaunchPlan) -> usize {
    let mut visited_sparkball = HashSet::new();
    let mut pos = launch_plan.start;
    visited_sparkball.insert(pos);

    for next_beacon in launch_plan.moves.iter() {
        let next_point = launch_plan.beacons.get(next_beacon).unwrap();
        pos = Coordinate { x: (pos. x + next_point.x)  / 2, y: (pos.y + next_point.y) / 2 };
        visited_sparkball.insert(pos);

    }
    let mut visited_firefly = HashSet::new();
    visited_sparkball.iter().for_each(|s| {s.neighbours().for_each(|n| if !visited_sparkball.contains(&n) {visited_firefly.insert(n);});});
    visited_firefly.len()
}

fn part3(launch_plan: &LaunchPlan) -> usize {
    let mut visited_sparkball = HashSet::new();
    let mut unvisited: VecDeque<Coordinate<i32>> = VecDeque::new();

    unvisited.push_back(launch_plan.start);

    while let Some(pos) = unvisited.pop_front() {
        if visited_sparkball.contains(&pos) {
            continue;
        }
        visited_sparkball.insert(pos);
        for next_beacon in launch_plan.beacons.keys() {
            let next_point = launch_plan.beacons.get(next_beacon).unwrap();
            let next_pos = Coordinate { x: (pos. x + next_point.x)  / 2, y: (pos.y + next_point.y) / 2 };
            unvisited.push_back(next_pos);
        }
    }

    let mut visited_firefly = HashSet::new();
    visited_sparkball.iter().for_each(|s| {s.neighbours().for_each(|n| if !visited_sparkball.contains(&n) {visited_firefly.insert(n);});});
    visited_firefly.len()
}


fn parse_data(data: &str) -> Result<LaunchPlan, Box<dyn Error>> {
    let mut beacons = HashMap::new();
    let mut start = Coordinate{x:0, y:0};
    let mut moves = Vec::new();

    for line in data.lines() {
        let mut sections = line.split('=');
        let destination = sections.next().ok_or("No destination")?;
        let value = sections.next().ok_or("No Value")?;

        match destination {
            "START" => {
                let mut nums = value[1..value.len()-1].split(",").map(|v| v.parse::<i32>().unwrap_or_default());
                start = Coordinate { x: nums.next().unwrap_or_default(), y:nums.next().unwrap_or_default()};
            }
            "MOVES" => {
                moves = value.chars().collect();
            }
            beacon => {
                let mut nums = value[1..value.len()-1].split(",").map(|v| v.parse::<i32>().unwrap_or_default());
                beacons.insert(beacon.chars().next().unwrap_or_default(), Coordinate { x: nums.next().unwrap_or_default(), y:nums.next().unwrap_or_default()});
            }
        }
    }

    Ok(LaunchPlan {
        start, beacons, moves
    })
}


#[cfg(test)]

mod tests {

    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "START=[5,0]
A=[0,0]
B=[10,0]
C=[5,10]
MOVES=ABCCBABCA";

    const P2TESTDATA: &str = "START=[5,0]
A=[0,0]
B=[10,0]
C=[5,10]
MOVES=BABCAABBCABCCCBBABCCCAAACABABCBCBBCAABBABBCACCBAABCBCBBBCBBBBBCCCAACAACB";

    const P3TESTDATA: &str="START=[0,0]
A=[0,0]
B=[80,15]
C=[5,30]";

    #[test]
    fn test_parser() -> Result<(), Box<dyn Error>>{
        assert_eq!(parse_data(P1TESTDATA)?, LaunchPlan {
            start: Coordinate { x: 5, y: 0 },
            beacons: HashMap::from([
                ('A', Coordinate { x: 0, y: 0 }),
                ('B', Coordinate { x: 10, y: 0 }),
                ('C', Coordinate { x: 5, y: 10 })]),
            moves: vec!['A', 'B', 'C', 'C', 'B', 'A', 'B', 'C', 'A'],
        });
        Ok(())
    }

    #[test]
    fn test_p1() {
        let launch_plan = parse_data(P1TESTDATA).unwrap();
        assert_eq!(part1(&launch_plan),8);
    }


    #[test]
    fn test_p2() {
        let launch_plan = parse_data(P1TESTDATA).unwrap();
        assert_eq!(part2(&launch_plan),25);
    }

    #[test]
    fn test_p2_b() {
        let launch_plan = parse_data(P2TESTDATA).unwrap();
        assert_eq!(part2(&launch_plan),46);
    }

    #[test]
    fn test_p3() {
        let launch_plan = parse_data(P2TESTDATA).unwrap();
        assert_eq!(part3(&launch_plan),42);
    }

    #[test]
    fn test_p3_b() {
        let launch_plan = parse_data(P3TESTDATA).unwrap();
        assert_eq!(part3(&launch_plan),432);
    }
}