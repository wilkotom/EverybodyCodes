use  std::{collections::{HashMap, HashSet, VecDeque}, error::Error};

use aochelpers::{Coordinate, Direction::{self, East, North, South, West}, get_everybodycodes_input};
fn main() -> Result<(), Box<dyn Error>> {
    let data = get_everybodycodes_input(17,2026, 1)?;
    println!("Part 1: {}", part1(&parse_data(&data)));

    let data: String = get_everybodycodes_input(17,2026, 2)?;
    println!("Part 2: {}", part2(&parse_data(&data)));


    let data: String = get_everybodycodes_input(17,2026, 3)?;
    println!("Part 3: {}", part2(&parse_data(&data)));

    Ok(())
}

fn part1(stone: &HashSet<Coordinate<i32>>) -> usize {
    let goal: Coordinate<i32> = Coordinate{ x: stone.iter().map(|c| c.x).max().unwrap_or(0), y: stone.iter().map(|c| c.y).max().unwrap_or(0)};
    let mut unvisited = VecDeque::new();
    let mut visited = HashSet::new();
    unvisited.push_back((Coordinate{x:0,y:0}, 0));
    while let Some((location, steps)) = unvisited.pop_front() {
        if visited.contains(&location) {
            continue;
        } else if location == goal {
            return steps;
        }
        for neighbour in location.neighbours() {
            if !visited.contains(&neighbour) && stone.contains(&neighbour){

                unvisited.push_back((neighbour, steps +1));
            }
        }
        visited.insert(location);

    }  
    0
}

fn part2(maze: &HashSet<Coordinate<i32>>) -> usize {

    let directions = [South, East, North, West];
    let goal: Coordinate<i32> = Coordinate{ x: maze.iter().map(|c| c.x).max().unwrap_or(0), y: maze.iter().map(|c| c.y).max().unwrap_or(0)};

    let mut steps = 1;
    let mut goal_steps = 0;
    let left_turns = HashMap::from([
        (North, West),
        (East, North),
        (South, East),
        (West,South)
    ]);
        let right_turns = HashMap::from([
        (North, East),
        (East, South),
        (South, West),
        (West,North)
    ]);

    let starting_position = (Coordinate { x: 0, y: 1 }, South);
    let mut  current_position = if maze.contains(&starting_position.0.neighbour(starting_position.1)) {
        (starting_position.0.neighbour(South), South)
    } else {
        (starting_position.0, East)
    };
    while current_position != starting_position {
        steps +=1;

        if current_position.0 == goal && goal_steps == 0{
            println!("Reached Goal in {} steps", steps);
            goal_steps = steps +1;
        }
        let turn = *right_turns.get(&current_position.1).unwrap();
        if maze.contains(&current_position.0.neighbour(current_position.1)) {
            current_position.0 = current_position.0.neighbour(current_position.1);
            
            if maze.contains(&current_position.0.neighbour(turn)) {
                current_position = (current_position.0.neighbour(turn), turn)
            }
            
        } else {
            // can't go left or straight on, must go left
            current_position.1 = *left_turns.get(&current_position.1).unwrap();
        }
    }
    println!("Part 3: lower of {} and {}", goal_steps, steps - goal_steps);
    steps
}




fn print_maze(stone: &HashSet<Coordinate<i32>>, current_loc: Coordinate<i32>) {
    let goal: Coordinate<i32> = Coordinate{ x: stone.iter().map(|c| c.x).max().unwrap_or(0), y: stone.iter().map(|c| c.y).max().unwrap_or(0)};
    for y in 0..=goal.y {
        for x in 0..=goal.x {
            if( Coordinate{x: x as i32,y: y as i32}) == current_loc {
                print!("@");
            } else if stone.contains(&Coordinate { x, y }) {
                print!("#");
            } else {
                print!(".");
            }
        }
        println!();
    }
}

fn parse_data(data: &str) -> HashSet<Coordinate<i32>> {
    let mut stone = HashSet::new();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                stone.insert(Coordinate { x: x as i32, y: y as i32 });
            }
        }
    }

    stone
}

#[cfg(test)]
mod tests {

    use super::*;
    const P1TESTDATA: &str = "####.######
#.#.##..#..
##.##.##..#
#.#.###.###
#.###.###.#
###.##.#.##";



    #[test]
    fn test_p1() {
        let stone = parse_data(P1TESTDATA);
        assert_eq!(part1(&stone), 21);
    }


    #[test]
    fn test_p2() {
        let stone = parse_data(P1TESTDATA);
        assert_eq!(part2(&stone), 94);
    }


    #[test]
    fn test_p3() {
        let stone = parse_data(P1TESTDATA);
        part2(&stone);

    }
}