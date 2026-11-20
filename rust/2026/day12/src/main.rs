use std::{collections::{HashSet, VecDeque}, error::Error, unimplemented};

use aochelpers::{Coordinate, Direction, Rectangle, get_everybodycodes_input};

fn main() -> Result<(), Box<dyn Error>> {
    let arena: HashSet<Coordinate<usize>> = load_map(&get_everybodycodes_input(12, 2026,1)?);
    println!("Part 1: {}", part1(&arena));
    let arena: HashSet<Coordinate<usize>> = load_map(&get_everybodycodes_input(12, 2026,2)?);
    println!("Part 2: {}", part1(&arena));
    let arena: HashSet<Coordinate<usize>> = load_map(&get_everybodycodes_input(12, 2026,3)?);
    println!("Part 3: {}", part1(&arena));
    Ok(())
}

fn part1(arena: &HashSet<Coordinate<usize>>) -> usize{
    
    extract_rectangles(arena).iter().map(smallest_side).sum()

}

fn smallest_side(r: &Rectangle<usize>) -> usize {
    println!("{:?}", r);
    (r.bottom_right.x - r.top_left.x +1).min(r.bottom_right.y - r.top_left.y +1)
}

fn load_map(data: &str) -> HashSet<Coordinate<usize>> {
    let mut stacks = HashSet::new();
    for (y, line) in data.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            if c == '#' {
                stacks.insert(Coordinate { x, y });
            }
        }
    }
    stacks

}

fn print_rectangles(rectangles: &[Rectangle<usize>]) {

    for rec in rectangles {
        for _ in 0..(rec.bottom_right.y - rec.top_left.y +1) {
            for _ in 0..(rec.bottom_right.x - rec.top_left.x +1) {
                print!("#")
            }
            println!()
        }
        println!()
    }

}

fn extract_rectangles(arena: &HashSet<Coordinate<usize>>) -> Vec<Rectangle<usize>> {
    let mut rectangles = Vec::new();
    let mut visited = HashSet::new();
    let bounds: Coordinate<usize> = Coordinate{x: arena.iter().map(|c| c.x).max().expect("Empty Arena"),  y: arena.iter().map(|c| c.y).max().unwrap()};
    for y in 0..=bounds.y {
        for x in 0..=bounds.x {
            if visited.contains(&Coordinate{x,y}) || !arena.contains(&Coordinate { x, y }){
                continue;
            }
            let mut shape = HashSet::new();
            let square = Coordinate{x,y};
            
            let mut unvisited = VecDeque::new();
            unvisited.push_back(square);

            while let Some(square) = unvisited.pop_front() {
                if shape.contains(&square) {
                    continue;
                }
                shape.insert(square);
                for neighbour in square.checked_neighbours() {
                    if !shape.contains(&neighbour) && arena.contains(&neighbour) {
                        unvisited.push_back(neighbour);
                    }
                }
            }
            let top_left = Coordinate{x: shape.iter().map(|c| c.x).min().expect("Empty Arena"),  y: shape.iter().map(|c| c.y).min().unwrap()};
            let bottom_right = Coordinate{x: shape.iter().map(|c| c.x).max().expect("Empty Arena"),  y: shape.iter().map(|c| c.y).max().unwrap()};
            // This is my horrible solution
            // Claude points out that there's a much simpler solution here: recursively tear 1xx strips off the shape
            match (shape.contains(&top_left), 
                    shape.contains(&Coordinate { x: bottom_right.x, y: top_left.y }), 
                    shape.contains(&Coordinate { x: top_left.x, y: bottom_right.y }), 
                    shape.contains(&bottom_right)) {
                (true, true, true, true) => {
                    println!("{:?}", (top_left, bottom_right));
                    if shape.len() == (bottom_right.x - top_left.x +1) * (bottom_right.y - top_left.y +1) {
                        shape.iter().for_each(|v| {visited.insert(*v);});
                        rectangles.push(Rectangle { top_left, bottom_right});
                    } else {
                        // This rectangle has a hole in it
                        let mut hole_top_left= Coordinate { x: top_left.x+1, y: top_left.y+1};
                        'outer: for x in top_left.x+1..=bottom_right.x-1 {
                            for y in top_left.y+1..=bottom_right.y-1 {
                                hole_top_left = Coordinate { x, y };
                                if !shape.contains(&hole_top_left){
                                    break 'outer;
                                }
                            }
                        }
                        let mut hole_bottom_right = hole_top_left;
                        while !shape.contains(&hole_bottom_right.neighbour(Direction::East)) {
                            hole_bottom_right.x +=1;
                        }
                        while !shape.contains(&hole_bottom_right.neighbour(Direction::South)) {
                            hole_bottom_right.y +=1;
                        }
                        println!("Hole: {} {}", hole_top_left, hole_bottom_right);
                        let quad_1 = [
                            Rectangle{ top_left, bottom_right: Coordinate{x: hole_top_left.x -1, y: bottom_right.y}},
                            Rectangle{ top_left: Coordinate { x: hole_top_left.x, y: top_left.y }, bottom_right: Coordinate{x: hole_bottom_right.x, y: hole_top_left.y -1}},
                            Rectangle{ top_left: Coordinate { x: hole_top_left.x, y: hole_bottom_right.y +1 }, bottom_right: Coordinate { x: hole_bottom_right.x, y: bottom_right.y }},
                            Rectangle{top_left: Coordinate { x: hole_bottom_right.x+1, y: top_left.y }, bottom_right}
                            ];
                        let quad_2 = [
                            Rectangle{ top_left, bottom_right: Coordinate{x: bottom_right.x, y: hole_top_left.y -1}},
                            Rectangle{ top_left: Coordinate { x: top_left.x, y: hole_top_left.y }, bottom_right: Coordinate{x: hole_top_left.x -1,  y: hole_bottom_right.y}},
                            Rectangle{ top_left: Coordinate { x: hole_bottom_right.x +1, y: hole_top_left.y }, bottom_right: Coordinate { x: bottom_right.x, y: hole_bottom_right.y }},
                            Rectangle{top_left: Coordinate { x: top_left.x, y: hole_bottom_right.y +1 }, bottom_right}
                            ];
                        println!("{:#?}", quad_1);
                        if quad_1.iter().map(smallest_side).sum::<usize>() < quad_2.iter().map(smallest_side).sum::<usize>() {
                            quad_1.iter().for_each(|v| rectangles.push(*v));
                        } else {
                            quad_2.iter().for_each(|v| rectangles.push(*v));
                        }
                    }
                },
                (true, true, true, false) => { // missing bottom right corner
                    println!("Polygon missing bottom right found at {}", top_left); 
                    let mut current_point = bottom_right;
                    while !shape.contains(&current_point.neighbour(Direction::North)) {
                        current_point.y -=1;
                    }
                    while !shape.contains(&current_point.neighbour(Direction::West)) {
                        current_point.x -=1;
                    }
                    let pair_1 = (
                        Rectangle{top_left, bottom_right: Coordinate { x: bottom_right.x, y: current_point.y -1 }},
                        Rectangle{top_left: Coordinate { x: top_left.x, y: current_point.y }, bottom_right: Coordinate { x:current_point.x -1, y: bottom_right.y }},
                    );
                    let pair_2 = (
                        Rectangle{top_left, bottom_right: Coordinate { x: current_point.x -1, y: bottom_right.y }},
                        Rectangle{top_left: Coordinate { x: current_point.x, y: top_left.y }, bottom_right: Coordinate { x:bottom_right.x, y:current_point.y-1 }},
                    );
                    if smallest_side(&pair_1.0) + smallest_side(&pair_1.1) < smallest_side(&pair_2.0) + smallest_side(&pair_2.1) {
                        rectangles.push(pair_1.0);
                        rectangles.push(pair_1.1);
                    } else {
                        rectangles.push(pair_2.0);
                        rectangles.push(pair_2.1);
                    }
                },
                (true, true, false, true) => {// missing bottom left corner
                    println!("Polygon missing bottom left found at {}", top_left);

                    let mut current_point = Coordinate{x: top_left.x, y: bottom_right.y};
                    while !shape.contains(&current_point.neighbour(Direction::North)) {
                        current_point.y -=1;
                    }
                    while !shape.contains(&current_point.neighbour(Direction::East)) {
                        current_point.x +=1;
                    }
                    let pair_1 = (
                        Rectangle{top_left, bottom_right: Coordinate { x: bottom_right.x, y: current_point.y -1 }},
                        Rectangle{top_left: Coordinate { x: current_point.x +1 , y: current_point.y }, bottom_right},
                    );
                    let pair_2 = (
                        Rectangle{top_left, bottom_right: Coordinate { x: current_point.x, y: current_point.y -1 }},
                        Rectangle{top_left: Coordinate { x: current_point.x +1 , y: top_left.y}, bottom_right},
                    );
                    if smallest_side(&pair_1.0) + smallest_side(&pair_1.1) < smallest_side(&pair_2.0) + smallest_side(&pair_2.1) {
                        rectangles.push(pair_1.0);
                        rectangles.push(pair_1.1);
                    } else {
                        rectangles.push(pair_2.0);
                        rectangles.push(pair_2.1);
                    }
                },
                (true, false, true, true) => { // missing top right corner
                    println!("Polygon missing top right found at {}", top_left);
                    let mut current_point = Coordinate{x: bottom_right.x, y: top_left.y};
                    while !shape.contains(&current_point.neighbour(Direction::South)) {
                        current_point.y +=1;
                    }
                    while !shape.contains(&current_point.neighbour(Direction::West)) {
                        current_point.x -=1;
                    }
                    let pair_1 = (
                        Rectangle{top_left, bottom_right: Coordinate { x: current_point.x -1, y: bottom_right.y }},
                        Rectangle{top_left: Coordinate { x: current_point.x , y: current_point.y +1 }, bottom_right},
                    );
                    let pair_2 = (
                        Rectangle{top_left, bottom_right: Coordinate { x: current_point.x -1, y: current_point.y }},
                        Rectangle{top_left: Coordinate { x: top_left.x  , y: current_point.y+1}, bottom_right},
                    );
                    if smallest_side(&pair_1.0) + smallest_side(&pair_1.1) < smallest_side(&pair_2.0) + smallest_side(&pair_2.1) {
                        rectangles.push(pair_1.0);
                        rectangles.push(pair_1.1);
                    } else {
                        rectangles.push(pair_2.0);
                        rectangles.push(pair_2.1);
                    }

                },
                (false, true, true, true) => { // missing top left corner 
                    println!("Polygon missing top left found at {}", top_left);

                    let mut current_point = top_left;
                    while !shape.contains(&current_point.neighbour(Direction::South)) {
                        current_point.y +=1;
                    }
                    while !shape.contains(&current_point.neighbour(Direction::East)) {
                        current_point.x +=1;
                    }
                    let pair_1 = (
                        Rectangle{
                            top_left: Coordinate { x:current_point.x+1, y: top_left.y }, 
                            bottom_right,
                        },
                        Rectangle{
                            top_left: Coordinate { x: top_left.x , y: current_point.y+1 }, 
                            bottom_right: Coordinate { x: current_point.x, y: bottom_right.y }
                    },
                    );
                    let pair_2 = (
                         Rectangle{
                            top_left: Coordinate { x:current_point.x+1, y: top_left.y }, 
                            bottom_right: Coordinate { x: bottom_right.x, y: current_point.y},
                        },
                        Rectangle{
                            top_left: Coordinate { x: top_left.x , y: current_point.y+1 }, 
                            bottom_right
                        },
                    );
                    if smallest_side(&pair_1.0) + smallest_side(&pair_1.1) < smallest_side(&pair_2.0) + smallest_side(&pair_2.1) {
                        rectangles.push(pair_1.0);
                        rectangles.push(pair_1.1);
                    } else {
                        rectangles.push(pair_2.0);
                        rectangles.push(pair_2.1);
                    }
                },
                _ => unimplemented!(),
            }
            shape.iter().for_each(|s| {visited.insert(*s);});
        }
    }
    rectangles
}


#[cfg(test)]
mod tests {

    use super::*;

    const P1TESTDATA: &str = "........#.
.##.......
.##..####.
.##..####.
.....####.
.###......";

    const P2TESTDATA: &str = "........#.
.##.......
.##..####.
.#...#....
.....#....
.####.....";

    const P2LARGER: &str = "...............................
.####....#####..#######........
.####....#####..#######........
.####....#####..#######........
.........#####.......##........
.........########....##........
.........########....##........
...............................
.######....#.....#.....###.....
...........#...........###.....
...........#......########.....
...........#......########.....
...........#......########.....
..................########.....
...............................";

const P3TESTDATA: &str = "..............................
.##########....##.....#######.
.##########.##.##..#..#######.
.####..####.##.##.....#.#####.
.##########.##.#####..#.#####.
.##########.##........#######.
..............................
.##########..################.
.##########..#..............#.
.#######..#..#..............#.
.#######..#..################.
.##########..################.
..............................";

    #[test]
    fn test_p1() {
        let arena = load_map(P1TESTDATA);
        assert_eq!(part1(&arena), 7)
    }

    #[test]
    fn test_p2() {
        let arena = load_map(P2TESTDATA);
        print_rectangles(&extract_rectangles(&arena));
        assert_eq!(part1(&arena), 6)
    }
    #[test]
    fn test_p2_big() {
        let arena = load_map(P2LARGER);
        print_rectangles(&extract_rectangles(&arena));
        assert_eq!(part1(&arena), 23)
    }

    #[test]
    fn test_p3() {
        let arena = load_map(P3TESTDATA);
        print_rectangles(&extract_rectangles(&arena));
        assert_eq!(part1(&arena), 29)
    }


}