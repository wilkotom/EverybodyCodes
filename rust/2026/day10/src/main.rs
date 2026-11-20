use std::{collections::{HashMap, HashSet}, error::Error, println, unimplemented};

use aochelpers::{Coordinate, Direction, get_everybodycodes_input};

enum Square {
    Wall,
    Open
}

#[derive(Debug, Clone, Copy)]
struct Ghost {
    location: Coordinate<usize>,
    facing: Direction,
    collisions: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    let (arena, ghosts) = parse_data(&get_everybodycodes_input(10, 2026, 1)?, 10000);
    println!("Part 1: {}", run_simulation(&arena, ghosts, 10));
    let (arena, ghosts) = parse_data(&get_everybodycodes_input(10, 2026, 2)?, 10000);
    println!("Part 2: {}", run_simulation(&arena, ghosts, usize::MAX));
    let (arena, ghosts) = parse_data(&get_everybodycodes_input(10, 2026, 3)?, 1000000000000);
    println!("Part 3: {}", run_simulation(&arena, ghosts, usize::MAX));

    Ok(())
}

fn run_simulation(arena: &HashMap<Coordinate<usize>, Square>, mut ghosts: Vec<Ghost>, step_limit: usize) -> usize {
    let mut steps = 0;
    let mut seen_states: HashMap<Vec<(Coordinate<usize>, Direction)>, (usize, Vec<usize>)> = HashMap::new();
    while !ghosts.is_empty() && steps < step_limit{
        let mut next_ghosts = Vec::new();
        
        for ghost in ghosts.iter() {
            let next_location = ghost.location.neighbour(ghost.facing);
            if let Some(Square::Open) = arena.get(&next_location) {
                next_ghosts.push(Ghost{facing: ghost.facing, location: next_location, collisions: ghost.collisions})
            } else {
                let next_ghost = Ghost{facing: 
                    match ghost.facing {
                            Direction::North => Direction::East,
                            Direction::East => Direction::South,
                            Direction::South => Direction::West,
                            Direction::West => Direction::North,
                            _ => unimplemented!()
                        }, location: ghost.location,
                collisions: ghost.collisions -1};
                if next_ghost.collisions > 0 {
                    next_ghosts.push(next_ghost);
                }
            }
        }
        let mut occupancy: HashMap<Coordinate<usize>, usize> = HashMap::new();
        for ghost in next_ghosts.iter() {
            *occupancy.entry(ghost.location).or_default() +=1;
        }
        let conflict_squares =  occupancy.iter().filter(|(_, c)| c > &&1).map(|(c, _)| c).collect::<HashSet<_>>();

        next_ghosts.iter_mut().for_each(|g| { 
            if conflict_squares.contains(&g.location) {
                    g.facing = match g.facing {
                    Direction::North => Direction::South,
                    Direction::East => Direction::West,
                    Direction::South => Direction::North,
                    Direction::West => Direction::East,
                    _ => unimplemented!()
                };
                g.collisions -=1;
            }
        });
        next_ghosts.retain(|g| g.collisions >0 );
        ghosts = next_ghosts;
        steps +=1;

        let state_hash_key = ghosts.iter()
            .map(|g| (g.location, g.facing))
            .collect::<Vec<_>>();
        let ghost_collisions = ghosts.iter().map(|g| g.collisions).collect::<Vec<_>>();

        if let Some((prev_steps, prev_collisions)) = seen_states.get(&state_hash_key) {

            let time_difference = steps - prev_steps;

            let collision_differences = prev_collisions.iter().zip(ghost_collisions.iter()).map(|(a,b)| a-b).collect::<Vec<_>>();

            let skips =  ghost_collisions.iter().zip(&collision_differences)
                .filter(|(_, d)| **d > 0)
                .map(|(v, d)| (v - 1) / d)
                .min()
                .unwrap_or(0);
            if skips > 1 {
                let mut reconstructed_ghosts = Vec::new();
                for (i, (loc, direction)) in state_hash_key.iter().enumerate() {
                    let new_collisions = ghost_collisions[i] - (skips * collision_differences[i]);
                    let new_ghost = Ghost{facing: *direction, collisions: new_collisions, location: *loc};
                    reconstructed_ghosts.push(new_ghost);
                    
                }
                ghosts = reconstructed_ghosts;
                // steps += time_difference * skips;
                seen_states.drain();
                steps += time_difference * skips;

            }
        } else {
            seen_states.insert(state_hash_key, (steps, ghost_collisions));
        }

        
    }
    if step_limit == usize::MAX { steps} else {ghosts.iter().map(|g| 10000 - g.collisions).sum()}
}

fn parse_data(data: &str, collision_ceiling: usize) -> (HashMap<Coordinate<usize>, Square>, Vec<Ghost>) {
    let mut arena = HashMap::new();
    let mut ghosts = Vec::new();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            match c {
                '#' => {arena.insert(Coordinate { x, y }, Square::Wall);},
                '.' => {arena.insert(Coordinate { x, y }, Square::Open);},
        
                '^' => {
                    arena.insert(Coordinate { x, y }, Square::Open);
                    ghosts.push(Ghost{location: Coordinate { x, y }, facing: Direction::North, collisions: collision_ceiling});
                    }
                'v' => {
                    arena.insert(Coordinate { x, y }, Square::Open);
                    ghosts.push(Ghost{location: Coordinate { x, y }, facing: Direction::South, collisions: collision_ceiling});
                    }
                '<' => {
                    arena.insert(Coordinate { x, y }, Square::Open);
                    ghosts.push(Ghost{location: Coordinate { x, y }, facing: Direction::West, collisions: collision_ceiling});
                    }
                '>' => {
                    arena.insert(Coordinate { x, y }, Square::Open);
                    ghosts.push(Ghost{location: Coordinate { x, y }, facing: Direction::East, collisions: collision_ceiling});
                    }
                _ => unimplemented!()
            }
        }
    }

    (arena, ghosts)
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "###########
#####.#####
###.....###
##.......##
##.>>.<<.##
#v...>...v#
##...v...##
##.......##
###.....###
#####.#####
###########";

    const P3TESTDATA: &str ="#######################
###########.###########
#######.^>.^.<^.#######
#####..<.>.v^>>^^<#####
####..v<^v.>.>v..^.####
###.................###
###.................###
##.......<...<.<....>##
##...v....>....v.v<.^##
##........###........##
##v......#####.......##
#.<......#####......>.#
##.......#####.......##
##........###........##
##...................##
##...................##
###.................###
###.................###
####...............####
#####.............#####
#######....v....#######
###########.###########
#######################";

    #[test]
    fn test_part1() {
        let (arena, ghosts) = parse_data(P1TESTDATA, 10000);
        assert_eq!(run_simulation(&arena, ghosts.clone(), 10),29);
    }
    #[test]
    fn test_part2() {
        let (arena, ghosts) = parse_data(P1TESTDATA, 10000);
        assert_eq!(run_simulation(&arena, ghosts, usize::MAX),50000);
    }


    #[test]
    fn test_part3() {
        let (arena, ghosts) = parse_data(P3TESTDATA, 1000000000000);
        assert_eq!(run_simulation(&arena, ghosts, usize::MAX),13314695352588);
    }
}