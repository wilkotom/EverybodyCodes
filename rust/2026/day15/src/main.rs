use std::{collections::{BTreeSet, BinaryHeap, HashMap}, error::Error, unimplemented};

use aochelpers::{Coordinate, Direction::{self, East, North, South, West}, Rectangle, ScoredItem, get_everybodycodes_input};
#[derive(PartialEq, Eq, Clone, Copy,Debug)]
enum Square {
    Wall,
    Sulphur,
    Empty
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MineArea {
    entrance: Coordinate<usize>,
    exit: Coordinate<usize>,
    bounds: Rectangle<usize>
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct PathEntry {
    ending: FacingCoord,
    sulphur: BTreeSet<Coordinate<usize>>,
    cost: usize

}

#[derive(Debug,Eq, PartialEq, Clone, Copy, Hash, PartialOrd, Ord)]
struct FacingCoord{
    location: Coordinate<usize>,
    facing: Direction
}

fn main() -> Result<(), Box<dyn Error>> {
    let data = get_everybodycodes_input(15, 2026, 1)?;
    let (arena, subs) = parse_data(&data);

    println!("Part 1: {}", subs.iter().map(|&s| find_best_path_length(&arena, s)).sum::<usize>());

    let data = get_everybodycodes_input(15, 2026, 2)?;
    let (arena, subs) = parse_data(&data);

    println!("Part 2: {}", find_at_least(&arena, &subs[0],2026));
    println!("Part 2: {}", part3(&arena, &subs[0],2026));

    let data = get_everybodycodes_input(15, 2026, 3)?;
    let (arena, subs) = parse_data(&data);
    println!("Part 3: {}", part3(&arena, &subs[0], 202620262026));

    Ok(())
}

fn part3(arena: &HashMap<Coordinate<usize>, Square>, mine: &MineArea, desired_sulphur: usize) -> usize {
    let (loop_sulphur, loop_cost) = find_best_loop(arena, mine);
    let best_loop_skips = (desired_sulphur / loop_sulphur) -2 ;
    let time_skip = best_loop_skips * loop_cost;
    let remaining_result = find_at_least(arena, mine, desired_sulphur - best_loop_skips * loop_sulphur);

    remaining_result + (time_skip)
}

fn find_vertices(arena: &HashMap<Coordinate<usize>, Square>, mine: &MineArea) -> BTreeSet<Coordinate<usize>> {
   let mut vertices = BTreeSet::from([mine.entrance,mine.exit]);
   for x in mine.bounds.top_left.x..=mine.bounds.bottom_right.x {
        for y in mine.bounds.top_left.y..=mine.bounds.bottom_right.y {
            let c = Coordinate { x, y };
            if arena.get(&c) == Some(&Square::Wall) { continue; }
            let neighbour_count = c.checked_neighbours().filter(|n| matches!(arena.get(n), Some(Square::Empty | Square::Sulphur))).count();
            if neighbour_count > 2 {
                vertices.insert(Coordinate{x,y});
            }
       }
   }
   vertices
}

fn identify_travel_paths(arena: &HashMap<Coordinate<usize>, Square>, mine: &MineArea) -> HashMap<FacingCoord, PathEntry> {

    let vertices = find_vertices(arena, mine);
    let mut vertex_paths = HashMap::new();
    for vertex in vertices.iter() {
        for initial_facing in [North, East, South, West]{
            let mut facing = initial_facing;
            if let Some(mut loc) = vertex.checked_neighbour(facing){
                if loc.x < mine.bounds.top_left.x || loc.x > mine.bounds.bottom_right.x ||  loc.y < mine.bounds.top_left.y || loc.y > mine.bounds.bottom_right.y  {
                    continue;
                }
                if let Some(current)  = arena.get(&loc) && current != &Square::Wall {
                    let mut steps = 1;
                    let mut collected_sulphur = BTreeSet::new();
                    while !vertices.contains(&loc) {
                        if let Some(Square::Sulphur) = arena.get(&loc) {
                            collected_sulphur.insert(loc);
                        }
                        if let Some(n) = loc.checked_neighbour(facing) &&  arena.get(&n) == Some(&Square::Wall) {
                            facing = match facing {
                                North => if arena.get(&loc.neighbour(East)) == Some(&Square::Wall) {
                                        West
                                    } else {
                                        East
                                    },
                                South => if arena.get(&loc.neighbour(West)) == Some(&Square::Wall) {
                                        East
                                    } else {
                                        West
                                    },
                                East => if arena.get(&loc.neighbour(North)) == Some(&Square::Wall) {
                                        South
                                    } else {
                                        North
                                    },
                                West => if arena.get(&loc.neighbour(South)) == Some(&Square::Wall) {
                                        North
                                    } else {
                                        South
                                    },
                                    _ => unimplemented!()
                            }
                        }
                        loc = loc.neighbour(facing);
                        steps +=1;
                    }
                    vertex_paths.insert(FacingCoord{location: *vertex, facing: initial_facing}, PathEntry{
                        ending: FacingCoord { location: loc, facing }, sulphur: collected_sulphur, cost: steps
                    });
                }
            }
        }
    }

   vertex_paths
}

fn find_sulphur(arena: &HashMap<Coordinate<usize>, Square>, mine: &MineArea) -> BTreeSet<Coordinate<usize>> {
    let mut sulphur = BTreeSet::new();
    for x in mine.bounds.top_left.x..=mine.bounds.bottom_right.x {
        for y in mine.bounds.top_left.y..=mine.bounds.bottom_right.y {
            if arena.get(& Coordinate { x, y }) == Some(&Square::Sulphur) { 
                sulphur.insert(Coordinate { x, y });
            }
       }
   }
   sulphur
}

fn find_best_loop(arena: &HashMap<Coordinate<usize>, Square>, mine: &MineArea) -> (usize, usize) {
    let paths = identify_travel_paths(arena, mine);
    let north_paths = paths.keys().filter(|p| p.facing == North );

    let mut best_ratio = 0_f64;
    let mut best_loop= (0,0);
    for north_loop in north_paths {
        let north_path = paths.get(north_loop).unwrap();
        for direction in [South, West, East, North] {
            for pair_loop in paths.keys().filter(|p| p.facing == direction ) {
                let pair_path = paths.get(pair_loop).unwrap();
                if pair_loop.location == north_path.ending.location && pair_path.sulphur == north_path.sulphur {
                    continue;
                }
                let path_sulphur = north_path.sulphur.len() + pair_path.sulphur.len();
                let path_length = north_path.cost + pair_path.cost + north_path.ending.location.x.abs_diff(pair_loop.location.x) + pair_path.ending.location.x.abs_diff(north_loop.location.x);
                let ratio = path_sulphur as f64 / path_length as f64;
                if ratio > best_ratio {
                    best_ratio = ratio;
                    best_loop = (path_sulphur, path_length);
                }
            }
        }   
    }
    for south_loop in paths.keys().filter(|p| p.facing == South ) {
        let south_path = paths.get(south_loop).unwrap();
        let path_sulphur = south_path.sulphur.len();
        let path_length = south_path.cost + south_loop.location.x.abs_diff(south_path.ending.location.x);
        let ratio = path_sulphur as f64 / path_length as f64;
        if ratio > best_ratio {
            best_ratio = ratio;
            best_loop = (path_sulphur, path_length);
        }
    }
    // println!("Winner is {} crossing {:?}", best_ratio, best_loop);
    best_loop
}


fn find_best_path_length(arena: &HashMap<Coordinate<usize>, Square>, mine: MineArea) -> usize {
    let paths = identify_travel_paths(arena, &mine);
    let sulphur = find_sulphur(arena, &mine);
    let empty_set = BTreeSet::new();
    let initial_state: ScoredItem<usize, (FacingCoord, BTreeSet<Coordinate<usize>>)> = ScoredItem{ cost: 0, item: (FacingCoord{location: mine.entrance, facing: East}, empty_set)};
    let mut next_states = BinaryHeap::new();
    next_states.push(initial_state);
    let goal = FacingCoord{location: mine.exit, facing: East};
    let mut seen_states = BTreeSet::new();

    while let Some(state) = next_states.pop() {
        if seen_states.contains(&state.item) {
            continue;
        }
        if state.item.0 == goal && state.item.1.iter().map(|c| c.to_owned()).collect::<BTreeSet<_>>() == sulphur {
            return state.cost;
        }
        seen_states.insert(state.item.clone());
        let next_facings = match state.item.0.facing {
            North => [West, North, East],
            East => [North, East, South],
            South => [East, South, West],
            West => [South, West, North],
            _ => unimplemented!()
        };
        for facing in next_facings {
            if let Some(next_destination) = paths.get(&FacingCoord { location: state.item.0.location, facing }) {
                let mut next_sulphur = state.item.1.clone();
                next_destination.sulphur.iter().for_each(|s| {next_sulphur.insert(*s);});
                next_states.push(ScoredItem { cost: state.cost + next_destination.cost , item: (next_destination.ending, next_sulphur) });
            }
        }

    }

    0
}

fn find_at_least(arena: &HashMap<Coordinate<usize>, Square>, mine: &MineArea, minimum_count: usize) -> usize {
    let paths = identify_travel_paths(arena, mine);

    let initial_state: ScoredItem<usize, (FacingCoord, usize)> = ScoredItem{ cost: 0, item: (FacingCoord{location: mine.entrance, facing: East}, 0)};
    let mut next_states = BinaryHeap::new();
    next_states.push(initial_state);
    let goal = FacingCoord{location: mine.exit, facing: East};
    let mut seen_states = BTreeSet::new();

    while let Some(state) = next_states.pop() {
        let cache_item = (state.item.0, state.item.1);
        if state.item.0 == goal  {
            if state.item.1 >= minimum_count {
                // println!("{:#?}", state.item.2);
                return  state.cost;
            }
            continue;
        } else if seen_states.contains(&cache_item){
            continue;
        } 


        // println!("Steps: {}, Sulphur {}", state.cost, state.item.1);
        seen_states.insert(cache_item);
        
        let next_facings = match state.item.0.facing {
            North => [West, North, East],
            East => [North, East, South],
            South => [East, South, West],
            West => [South, West, North],
            _ => unimplemented!()
        };
        let (current_location, current_sulphur) = state.item;
        for facing in next_facings {            
            if let Some(next_destination) = paths.get(&FacingCoord { location: current_location.location, facing }) {
                let next_sulphur = current_sulphur + next_destination.sulphur.len();

                next_states.push(ScoredItem { cost: state.cost + next_destination.cost , item: (next_destination.ending, next_sulphur) });
            }
        }

    }

    minimum_count
}

fn parse_data(data: &str) -> (HashMap<Coordinate<usize>, Square>, Vec<MineArea>) {
    let mut arena = HashMap::new();
    let mut bounds = Rectangle { top_left: Coordinate{x:0, y:0}, bottom_right: Coordinate { x: 0, y: 0 }};
    let mut start = Coordinate{x:0, y:0};
    let mut end = Coordinate{x:0, y:0};
    for (y, line) in data.lines().enumerate() {
        for (x,c) in line.chars().enumerate() {
            match c {
                'S' => {arena.insert(Coordinate { x, y },  Square::Empty);
                        start = Coordinate { x, y };},
                'E' => {arena.insert(Coordinate { x, y },  Square::Empty);
                        end = Coordinate { x, y };}
                '@' => {arena.insert(Coordinate { x, y },  Square::Sulphur);},
                '.' => {arena.insert(Coordinate { x, y },  Square::Empty);},
                '#' => {arena.insert(Coordinate { x, y },  Square::Wall);},
                _ => unimplemented!()
            }
            bounds.bottom_right.x = x;
        }
        bounds.bottom_right.y = y;
    }
    (arena, vec![MineArea { entrance: start, exit: end, bounds }])
}



#[cfg(test)]
mod tests {
    use super::*;

    const P1TESTDATA: &str = "#####################################################
#.@.........#................#.....................##
#.#########@#.##############.#.###################.##
#.#.......#.#.##..........##.#.###..@..@......@###.##
#.#.#####.#.#.##.########.##.#.###@###########.###.##
#.#.#@@@#.#.#.##.##....##.##@#.###.###.....###.###.##
#.#.#.#.#.#.#.##.##.##.##.##.#.###.###.###.###.###.##
S...................................................E
#.#.#.#.#.#.#.##.##.##.##.##.#.###.###.###.###.###@##
#.#.#...#.#.#.##@##.@..##.##.#.###.###@....###.###.##
#.#.#####.#.#.##.########.##.#.###.###########.###.##
#.#.......#.#.##..@.......##.#.###.............###.##
#.#########.#.##############.#.###################.##
#...........#................#................@....##
#####################################################";

    const P3TESTDATA: &str = "#####################################################
#.@.........#................#..........@..........##
#.#########@#.##############.#.###################.##
#.#...@...#.#.##.....@....##.#.###..@..@......@###.##
#.#.#####.#.#.##.########.##.#.###@###########.###.##
#.#.#@@@#.#.#.##.##..@.##.##@#.###.###..@..###.###.##
#.#.#.#.#.#.#.##.##.##.##.##.#.###.###.###.###.###.##
S...................................................E
#.#.#.#.#.#.#.##.##.##.##.##.#.###.###.###.###.###@##
#.#.#.@.#.#.#.##@##.@..##.##.#.###.###@....###.###.##
#.#.#####.#.#.##.########.##.#.###.###########.###.##
#.#...@...#.#.##..@.......##.#.###......@......###.##
#.#########.#.##############.#.###################.##
#.....@.....#........@.......#................@....##
#####################################################";

    #[test]
    fn test_p1() {
        let (arena, subs) = parse_data(P1TESTDATA);

        assert_eq!(subs.iter().map(|&s| find_best_path_length(&arena, s)).sum::<usize>(), 184);


    }

    #[test]
    fn test_p2() {
        let (arena, subs) = parse_data(P1TESTDATA);
        let answer= find_at_least(&arena, &subs[0], 2026);
        assert_eq!(answer, 5448);


    }


    #[test]
    fn test_p3() {
        let (arena, subs) = parse_data(P3TESTDATA);

        assert_eq!(part3(&arena, &subs[0], 202620262026),540320698784) ;


    }
}