use std::{collections::HashSet, error::Error, println};

use aochelpers::{Coordinate, get_everybodycodes_input};

fn main() -> Result<(), Box<dyn Error>> {
    let (map, bounds) = parse_data(&get_everybodycodes_input(5, 2026, 1)?);
    let island = part1(&map, &bounds);
    println!("Part 1: {}", island.len());
    let (map, bounds) = parse_data(&get_everybodycodes_input(5, 2026, 2)?);
    let island = part1(&map, &bounds);
    let sand = part2(&island);
    println!("Part 2: {}", sand.len());
    let (map, bounds) = parse_data(&get_everybodycodes_input(5, 2026, 3)?);
    let mut island = part1(&map, &bounds);
    let sand = part2(&island);
    let trees = part3(&mut island, &sand);
    println!("Part 3: {}", trees.len());
    Ok(())
}

fn part1(dark_squares: &HashSet<Coordinate<i32>>, bounds: &Coordinate<i32>) -> HashSet<Coordinate<i32>> {

    let starting_point = Coordinate{x: bounds.x / 2, y: bounds.y / 2};
    let mut island = HashSet::from([starting_point]);
    let mut unchecked = vec![starting_point];
    loop {
        let mut discovered = Vec::new();
        for square in unchecked {
            for neighbour in square.extended_neighbours() {
                if !island.contains(&neighbour) && neighbour.extended_neighbours().filter(|n| island.contains(n) || dark_squares.contains(n)).count() >=5 {
                    discovered.push(neighbour);
                }
            }
        }
        discovered.retain(|c| island.insert(*c));
        if discovered.is_empty(){
            break;
        }
        unchecked = discovered

    }

    island
}

fn part2(land: &HashSet<Coordinate<i32>>) -> HashSet<Coordinate<i32>> {

    let mut sand = land.iter().filter(|l| l.extended_neighbours().any(|l| !land.contains(&l))).copied().collect::<HashSet<_>>();
    let mut unchecked = land.iter().filter(|l| l.extended_neighbours().any(|l| !land.contains(&l))).copied().collect::<Vec<_>>();
    loop {
        let mut discovered = Vec::new();
        for square in unchecked {
            for neighbour in square.extended_neighbours() {
                if !sand.contains(&neighbour) && neighbour.extended_neighbours().filter(|n| sand.contains(n)).count() >=5{
                    discovered.push(neighbour);
                }
            }
        }
        discovered.retain(|c| sand.insert(*c));
        if discovered.is_empty() {
            break;
        }
        unchecked = discovered


    }

    sand.iter().copied().collect()
}

fn part3(land: &mut HashSet<Coordinate<i32>>, sand:  &HashSet<Coordinate<i32>>) -> HashSet<Coordinate<i32>> {

    
    sand.iter().for_each(|s| {land.remove(s);});

    let tree_surround = |c| (-2..=2).flat_map(move |x| (-2..=2).map(move |y: i32| Coordinate{x,y}))
        .filter(|c| *c != Coordinate{x:0, y: 0} &&  !(c.x.abs() == c.y.abs() && c.x.abs() == 2)).map(move |v| v+c);

    let mut trees = land.iter().filter(|&&c| tree_surround(c).all(|s| land.contains(&s))).copied().collect::<HashSet<_>>();

    for _ in 0..2 {
        let mut new_trees = HashSet::new();
        for tree in trees.iter() {
            for neighbour in tree.extended_neighbours().filter(|n| !trees.contains(n)) {
                if neighbour.extended_neighbours().filter(|n| trees.contains(n)).count() >=4 {
                    new_trees.insert(neighbour);
                }
            }
            
        }
        trees.extend(new_trees);
    }

    trees
}


fn print_island(dark_squares: &HashSet<Coordinate<i32>>, land: &HashSet<Coordinate<i32>>, sand:  &HashSet<Coordinate<i32>>, trees: &HashSet<Coordinate<i32>>, bounds: &Coordinate<i32>) {
    for y in 0..=bounds.y {
        for x in 0..=bounds.x {
            if trees.contains(&Coordinate { x, y }) {
                print!("\x1b[38m@\x1b[0m");
            } else if sand.contains(&Coordinate { x, y }) {
                print!("\x1b[33m=\x1b[0m");
            } else  if land.contains(&Coordinate { x, y }) {
                print!("\x1b[32m#\x1b[0m");
            } else if dark_squares.contains(&Coordinate { x, y }) {
                print!("1");
            } else {
                print!("0");
            }
        }
        println!();
    }

}

fn parse_data(data: &str) -> (HashSet<Coordinate<i32>>,Coordinate<i32>) {
    // println!("{}", data);
    let mut dark_squares = HashSet::new();
    let mut bounds  = Coordinate{x: 0, y:0};
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '1' {
                dark_squares.insert(Coordinate { x: x as i32, y: y as i32 });
            }
            bounds.x = bounds.x.max(x as i32);
        }
        bounds.y = bounds.y.max(y as i32);
    }
    (dark_squares, bounds)
}

#[cfg(test)]
mod tests {

    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "010100100100001101000
111101001000001110000
101111011000101010011
001000101010000100000
000110100110011001100
000001110111111000000
101100010101011110000
001101100000001010011
001001001111010001001
100011011110011010101
001100101110010010000";

    #[test]
    fn test_part1() {
        let (dark_squares, bounds) = parse_data(P1TESTDATA);
        let mut land = part1(&dark_squares, &bounds);
        assert_eq!(land.len(), 137);
        let sand = part2(&land);
        assert_eq!(sand.len(), 69);
        let trees = part3(&mut land, &sand);
        print_island(&dark_squares, &land, &sand, &trees, &bounds);
    }
}