use std::{collections::{BinaryHeap, HashMap, HashSet}, error::Error};
use itertools::Itertools;

use aochelpers::{Coordinate, Direction::{East, North, South, West}, ScoredItem, get_everybodycodes_input};

fn main() -> Result<(), Box<dyn Error>> {
    let grid: HashMap<Coordinate<i32>, char> = parse_data(&get_everybodycodes_input(14, 2026, 1)?);
    println!("{}", part1(&grid).values().sum::<usize>());
    let grid: HashMap<Coordinate<i32>, char> = parse_data(&get_everybodycodes_input(14, 2026, 2)?);
    let join_costs: HashMap<(char, char), usize> = part1(&grid);
    println!("Part 2 {}",part2(&join_costs));

    let grid: HashMap<Coordinate<i32>, char> = parse_data(&get_everybodycodes_input(14, 2026, 3)?);
    let join_costs: HashMap<(char, char), usize> = part1(&grid);
    println!("Part 3 {}",part3(&join_costs));

    Ok(())
}


fn parse_data(data: &str) -> HashMap<Coordinate<i32>,char> {
    let mut grid = HashMap::new();
    for (y, line) in data.lines().enumerate() {
        for (x,c) in line.chars().enumerate() {
            grid.insert(Coordinate { x: x as i32, y: y as i32 }, c);
        }
    }

    grid
}

fn part3(border_counts: &HashMap<(char, char), usize>) -> usize {
    let all_parts = border_counts.keys().flat_map(|(k1, k2)| [*k1, *k2]).collect::<Vec<_>>();
    let mut best = usize::MAX;
    for pair in all_parts.iter().filter(|c| c != && ' ').combinations(2) {
        let mut new_counts = border_counts.clone();
        for ((k1,k2),v) in new_counts.iter_mut() {
            if pair[0] == k1 || pair[0] == k2 || pair[1] == k1 || pair[1] == k2 {
                *v =0;
            }
        }
        println!("Attempt to zero-cost {:?}", pair);
        best = best.min(part2(&new_counts));
    }


    best
}

fn part2(border_counts: &HashMap<(char, char), usize>) -> usize {

    let mut visited = HashSet::from([' ']);
    let all_parts = border_counts.keys().flat_map(|(k1, k2)| [*k1, *k2]).collect::<HashSet<_>>();
    let mut cost = 0;
    while visited.len() < all_parts.len() {
        let mut next_piece = ' ';
        let mut best_cost = usize::MAX;

        for &left in visited.iter() {
            for &right in all_parts.iter().filter(|c| !visited.contains(c)) {
                if let Some(&cost) = border_counts.get(&(left, right)) && cost < best_cost {
                    best_cost = cost;
                    next_piece = right
                } else if let Some(&cost) = border_counts.get(&(right, left)) && cost < best_cost {
                    best_cost = cost;
                    next_piece = right;
                }

            }
        }
        visited.insert(next_piece);
        cost += best_cost
    }
    cost
}
fn part2_bad(border_counts: &HashMap<(char, char), usize>) -> usize {

    let mut unprocessed = BinaryHeap::new();
    let starting_state = ScoredItem{cost: 0, item: " ".to_string()};
    let all_parts = border_counts.keys().flat_map(|(k1, k2)| [*k1, *k2]).collect::<HashSet<_>>();
    println!("All Parts: {:?}", all_parts);
    let mut seen_scores: HashMap<String, usize> = HashMap::new();
    unprocessed.push(starting_state);
    while let Some(candidate) = unprocessed.pop() {
        // println!("{:?}", candidate);
        if all_parts.iter().all(|&c| candidate.item.contains(c)) {
            return  candidate.cost;
        }
        if let Some(&best_score) = seen_scores.get(&candidate.item) && best_score <= candidate.cost {
            continue;
        }
        seen_scores.insert(candidate.item.clone(), candidate.cost);
        println!("{:?}", all_parts.iter().filter(|&&c| !candidate.item.contains(c)).collect::<Vec<_>>());
        for next_part in all_parts.iter().filter(|&&c| !candidate.item.contains(c)) {
            // println!("Next: {}", next_part);
            for join_to_part in candidate.item.chars() {
                let mut next_candidate = candidate.item.chars().collect::<Vec<_>>();
                next_candidate.push(*next_part);
                next_candidate.sort();
                let next_candidate_str = next_candidate.iter().collect::<String>();
                if let Some(&cost) = border_counts.get(&(*next_part, join_to_part)) {
                    let previous_best = seen_scores.get(&next_candidate_str).unwrap_or(&usize::MAX);
                    if  cost + candidate.cost < *previous_best {
                        unprocessed.push(ScoredItem { cost: cost + candidate.cost, item: next_candidate_str });
                    } 
                } else if let Some(&cost) = border_counts.get(&(join_to_part, *next_part)) {
                    let previous_best = seen_scores.get(&next_candidate_str).unwrap_or(&usize::MAX);
                    if  cost + candidate.cost < *previous_best {
                        unprocessed.push(ScoredItem { cost: cost + candidate.cost, item: next_candidate_str });
                    } 
                }
            }

        }

    }

    0
}


fn part1(grid: &HashMap<Coordinate<i32>,char>) -> HashMap<(char, char), usize> {
    let mut border_counts: HashMap<(char, char), usize> = HashMap::new();

    for (loc, label) in grid.iter() {
        for direction in [North, South, East, West] {
            let border_label = grid.get(&loc.neighbour(direction)).unwrap_or(&' ');
            // To avoid double counting, we record only one pemutation of sides
            if border_label != label && !border_counts.contains_key(&(*border_label,*label)) {
                *border_counts.entry((*label, *border_label)).or_default() +=1;
            }
        }
    }
    border_counts
}


#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "AAAEEEFFFF
AADDDDDGFF
BACDDIGGFF
BABBIIIGGH
BBBBIIIIHH";

    const P2TESTDATA: &str ="IIIIIILOHHHHHHHHGGGGGQSRRRRKKK
IIIIIILOOHHHHHHGGXGGGQSRRRRKKK
PPPPILLLOOOODDHBGGGGGQSSRRRKKK
PPZPLLLLFFOODDBBBBGGQQQSSRKKKK
PPPPLLLLFFFONDDDBBMGGQQSSKKJJJ
PPPCCCCCCFFONNDDMMMGQQQSSSKJJJ
PCCCCCCCCFFNNDDDDMAAQQQSSSKKJJ
PPCCECCCFFNNNNDADMAATQTTSSSJJJ
PPEEEEECCFFNNAAAMMATTTTTSTSSSJ
PPEEEEEEEFFNNNAAAAAATTTTTTSSJJ";

    #[test]
    fn test_p1() {
        let grid = parse_data(P1TESTDATA);
        assert_eq!(part1(&grid).values().sum::<usize>(), 67);
    }

    #[test]
    fn test_p2() {
        let grid = parse_data(P2TESTDATA);
        let join_costs: HashMap<(char, char), usize> = part1(&grid);
        assert_eq!(part2(&join_costs), 63);
    }


    #[test]
    fn test_p3() {
        let grid = parse_data(P2TESTDATA);
        let join_costs: HashMap<(char, char), usize> = part1(&grid);
        assert_eq!(part3(&join_costs), 21);
    }


}