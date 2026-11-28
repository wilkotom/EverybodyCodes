use std::{collections::HashMap, error::Error, println, unimplemented};

use aochelpers::{Coordinate, Direction, get_everybodycodes_input};

struct Tree{
    height: i32,
    shade: i32
}

fn main() -> Result<(), Box<dyn Error>> {
    let p1map: HashMap<Coordinate<i32>, Tree> = parse_data(&get_everybodycodes_input(8, 2026, 1)?);
    println!("Part 1: {}", part1(p1map));
    let p2map: HashMap<Coordinate<i32>, Tree> = parse_data(&get_everybodycodes_input(8, 2026, 2)?);
    println!("Part 2: {}", part2(p2map));
    let p3map: HashMap<Coordinate<i32>, Tree> = parse_data(&get_everybodycodes_input(8, 2026, 3)?);
    println!("Part 3: {}", part3(p3map));

    Ok(())
}

fn part1(mut forest: HashMap<Coordinate<i32>, Tree>) -> usize {
    let mut growing = 0;
    let bounds: Coordinate<i32> = Coordinate{x: forest.keys().map(|c| c.x).max().unwrap(),y: forest.keys().map(|c| c.y).max().unwrap()};
    calculate_shadow(&mut forest, Direction::NorthWest, &bounds);
    for tree in forest.values() {
        if tree.height > tree.shade {
            growing +=1;
        }
    }

    growing
}

fn part2(mut forest: HashMap<Coordinate<i32>, Tree>) -> usize {
    let mut growing = 0;
    let bounds = Coordinate{x: forest.keys().map(|c| c.x).max().unwrap(),y: forest.keys().map(|c| c.y).max().unwrap()};
    for direction in [Direction::NorthWest, Direction::NorthEast, Direction::East, Direction::SouthEast, Direction::SouthWest, Direction::West] {
        calculate_shadow(&mut forest, direction, &bounds);
        for tree in forest.values() {
            if tree.height > tree.shade {
                growing +=1;
            }
        }
    }
    growing
}

fn part3(mut forest: HashMap<Coordinate<i32>, Tree>) -> usize {
    let directions =  [Direction::NorthWest, Direction::NorthEast, Direction::East, Direction::SouthEast, Direction::SouthWest, Direction::West];
    let bounds = Coordinate{x: forest.keys().map(|c| c.x).max().unwrap(),y: forest.keys().map(|c| c.y).max().unwrap()};
    let mut round = 0;
    let mut warriors = 0;
    let mut energy = 0;
    while warriors < 100000 { 
        let direction = directions[round % 6];
        let mut new_warriors = 0;
        let mut new_energy = 0;
        calculate_shadow(&mut forest, direction, &bounds);
        for ent in forest.values_mut() {
            if ent.height < 1{
                ent.height +=1;
                continue;
            }
            if ent.height > ent.shade {
                ent.height +=1;
                new_energy +=1;
            }

            if ent.height > 9 {
                new_warriors +=1;
                ent.height = -2;
            }

        }
        warriors += new_warriors;
        energy += new_energy;

        round +=1;
    }
    energy
}


fn calculate_shadow(forest: &mut HashMap<Coordinate<i32>, Tree>, direction: Direction, bounds: &Coordinate<i32>) {
    // let bounds = Coordinate{x: forest.keys().map(|c| c.x).max().unwrap(),y: forest.keys().map(|c| c.y).max().unwrap()};
    let reverse = [Direction::SouthEast, Direction::SouthWest, Direction::East].contains(&direction);    
    let y_iterator: Box<dyn Iterator<Item = i32>> =if !reverse  {Box::new(0..=bounds.y)} else {Box::new((0..=bounds.y).rev())};
    for y in y_iterator {
        let x_iterator: Box<dyn Iterator<Item = i32>> =if !reverse  {Box::new(0..=bounds.x)} else {Box::new((0..=bounds.x).rev())};
        for x in x_iterator {
            if !forest.contains_key(&Coordinate { x, y }) {
                continue;
            }
            let new_shade = if let Some(neighbour) = forest.get(&(Coordinate{x, y } + match direction {
                Direction::NorthWest => Coordinate{x: -1, y: -1},
                Direction::NorthEast => Coordinate{x: 1, y: -1},
                Direction::East => Coordinate{x: 2, y: 0},
                Direction::SouthEast => Coordinate{x: 1, y: 1},
                Direction::North |Direction::South => unimplemented!(),
                Direction::SouthWest => Coordinate{x: -1, y: 1},
                Direction::West => Coordinate{x: -2, y: 0},
            })) {
                neighbour.height.max(neighbour.shade) -1
            } else {
                0
            };
            let tree = forest.get_mut(&Coordinate { x, y }).expect("Tree not found. This should never happen");
            tree.shade = new_shade;
        }

    }

}

fn parse_data(data: &str) -> HashMap<Coordinate<i32>, Tree> {
    let mut map = HashMap::new();
    let mut bounds = Coordinate{x:0, y:0};
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            bounds.x = bounds.x.max(x as i32);
            match c {
                '.' => {},
                c if c.is_ascii_digit() => {
                    let height = c.to_digit(10).unwrap() as i32;
                    map.insert(Coordinate { x: x as i32, y: y as i32 }, Tree{height,shade: 0});
                }
                _ => unimplemented!()
            }
        }
        bounds.y = bounds.y.max(y as i32);
    }
    map
}

#[cfg(test)]
mod tests {
    use super::*;

    const P1TESTDATA: &str = "....1.9.6.1.7....
...9.2.3.3.8.1...
..7.8.3.5.1.4.3..
.4.6.7.4.1.1.8.9.
4.5.3.6.5.8.9.4.9
.9.5.1.5.6.2.8.9.
..7.7.6.4.6.2.4..
...9.3.8.3.8.4...
....1.6.6.2.8....";

    #[test]
    fn test_p1() {
        let map = parse_data(P1TESTDATA);
        assert_eq!(part1(map), 32);
    }
    
    #[test]
    fn test_p2() {
        let map = parse_data(P1TESTDATA);
        assert_eq!(part2(map), 187);
    }

        
    #[test]
    fn test_p3() {
        let map = parse_data(P1TESTDATA);
        assert_eq!(part3(map),899889);
    }
}