use std::{collections::HashMap, error::Error, unimplemented};

use aochelpers::Coordinate;

enum Square {
    Wall,
    Gold,
    Empty
}

fn main() -> Result<(), Box<dyn Error>> {

    Ok(())
}

fn part1(arena: &HashMap<Coordinate<usize>, Square>) -> usize {

    0
}

fn parse_data(data: &str) -> HashMap<Coordinate<usize>, Square> {
    let mut arena = HashMap::new();
    for (y, line) in data.lines().enumerate() {
        for (x,c) in line.chars().enumerate() {
            arena.insert(Coordinate { x, y },  match c {
                '@' => Square::Gold,
                '.' => Square::Empty,
                '#' => Square::Wall,
                _ => unimplemented!()
            });
        }
    }

    arena
}