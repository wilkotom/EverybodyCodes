use std::{collections::{HashMap, HashSet}, error::Error, println};

use aochelpers::get_everybodycodes_input;

fn main() -> Result<(), Box<dyn Error>> {
    let input: String = get_everybodycodes_input(6, 2026, 1)?;
    let (contains, _) = parse_data(&input);
    println!("Part 1: {}", part1(&contains, "NULL").len());
    let input: String = get_everybodycodes_input(6, 2026, 2)?;
    let (_, contained_by) = parse_data(&input);
    println!("Part 2: {}", part1(&contained_by, "NULL").len());
    let input: String = get_everybodycodes_input(6, 2026,3)?;
    let (_, contained_by) = parse_data(&input);
    println!("Part 3: {}", part3(&contained_by));

    Ok(())
}

fn part1<'a>(contains: &HashMap<&'a str, Vec<&'a str>>, root: &str) -> HashSet<&'a str> {
    let mut ingredients = contains.get(root).expect("No entry found in table for root node").to_vec();
    let mut visited: HashSet<&str>= HashSet::new();
    while let Some(next_ingredient) =  ingredients.pop(){
        if visited.contains(next_ingredient) || next_ingredient == root {
            continue;
        }
        visited.insert(next_ingredient);
        contains.get(next_ingredient).unwrap_or(&Vec::new()).iter().for_each(|i| ingredients.push(*i));
        
    }
    visited
}

fn part3<'a>(contains: &HashMap<&'a str, Vec<&'a str>>) -> usize {
    let suspect_ingredients = ["NULLv1", "NULLv2", "NULLv3"];

    let mut suspects: Vec<HashSet<&str>> = Vec::new();
    for ingredient in suspect_ingredients {
        let new_suspects = part1(contains, ingredient);
        suspects.push(new_suspects);
    }
    let mut unsafe_ingredients= HashSet::new();
    for i  in 0..suspect_ingredients.len(){
        for j in i+1..suspect_ingredients.len() {
            let appears_in_both = suspects[i].intersection(&suspects[j]).collect::<HashSet<_>>();
            unsafe_ingredients = unsafe_ingredients.union(&appears_in_both).copied().collect();
        }
    }
    
    unsafe_ingredients.len()
}


fn parse_data(data: &str) -> (HashMap<&str, Vec<&str>>, HashMap<&str, Vec<&str>>) {
    let mut contains: HashMap<&str, Vec<&str>> = HashMap::new();
    let mut is_contained_by: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in data.lines() {
        let mut entries = line.split(':');
        let item = entries.next().expect("No item found");
        let subingredients = entries.next().expect("No ingredients list").split(',').collect::<Vec<_>>();
        for &subingredient in subingredients.iter() {
            is_contained_by.entry(subingredient).or_default().push(item);
        }
        contains.insert(item, subingredients);

    }


    (contains, is_contained_by)
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "BRDS:FLWR,SLTT,YSTS
FLWR:SLTT,YSTS
SLTT:YSTS,MLKK,BTTR
NULL:BRDS,FLWR,SLTT
YSTS:BRDS,FLWR
MLKK:SPCS,NULL
HNYN:BRDS,FLWR,SLTT,YSTS";

    const P3TESTDATA: &str = "MEAL:BRDS,CAKE,DOUG
BRDS:DOUG,FLWR
CAKE:DOUG,FLWR,NULLv2,NULLv3
DOUG:FLWR,YSTS,SLTT,NULLv1
FLWR:BRDS,DOUG
YSTS:SPCS
SOUP:BRDS,CAKE,DOUG,FLWR";

    #[test]
    fn test_parser() {
        let (contains, _) = parse_data(P1TESTDATA);
        println!("{:#?}", contains);
    }


    #[test]
    fn test_part1() {
        let (contains, is_contained_by) = parse_data(P1TESTDATA);
        assert_eq!(part1(&contains, "NULL").len(), 7);
        assert_eq!(part1(&is_contained_by, "NULL").len(), 6);

    }

    #[test]
    fn test_part3() {
        let (_, is_contained_by) = parse_data(P3TESTDATA);
        assert_eq!(part3(&is_contained_by), 3);

    }

}
