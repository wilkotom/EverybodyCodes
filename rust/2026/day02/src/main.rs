use std::{collections::{HashMap, HashSet}, error::Error};

use aochelpers::get_everybodycodes_input;


fn main() -> Result<(), Box<dyn Error>>    {
    let p1data = parse_data(&get_everybodycodes_input(2, 2026, 1)?);
    println!("Part 1: {}", part1(&p1data));
    let p2data = parse_data(&get_everybodycodes_input(2, 2026, 2)?);
    println!("Part 2: {}", part1(&p2data));
    let p3data = parse_data(&get_everybodycodes_input(2, 2026, 3)?);
    println!("Part 3: {}", part1(&p3data));
    Ok(())
}

fn part1(descriptions: &[Vec<(char, char)>]) -> i64 {
    descriptions.iter().map(|d| part2_single_line(&d)).sum()
}



fn part2_single_line(descriptions: &[(char,char)]) -> i64{
    let mut comparators: HashMap<char, HashSet<char>> = HashMap::new();

    for (lower, upper) in descriptions {
        comparators.entry(*lower).or_default();
        comparators.entry(*upper).or_default().insert(*lower);
        
    }
    println!("{:#?}", comparators);
    let mut unresolved = true;
    while unresolved {
        unresolved = false;
        let comps_clone = comparators.clone();
        for k in comps_clone.keys() {
            let mut new_entry = HashSet::new();
            for entry in comparators.get(&k).unwrap() {
                comparators.get(entry).unwrap_or(&HashSet::new()).iter().for_each(|v| {new_entry.insert(*v);});
                new_entry.insert(*entry);
            }
            if &new_entry != comparators.get(k).unwrap_or(&HashSet::new()) {
                comparators.insert(*k, new_entry);
                unresolved = true;

            }
        }
    }

    let mut keys = comparators.keys().copied().collect::<Vec<_>>();
    keys.sort_by(|a,b| comparators.get(b).unwrap_or(&HashSet::new()).len().cmp(&comparators.get(a).unwrap_or(&HashSet::new()).len()));

    keys.iter().collect::<String>().parse::<i64>().unwrap_or_default()
}

fn parse_data(data: &str) -> Vec<Vec<(char,char)>> {

    let mut parsed = Vec::new();
    
    for line in data.lines() {
        let mut order = Vec::new();
        for token in line.split_ascii_whitespace() {
            let tokens: Vec<char> = token.chars().take(3).collect();
            if tokens[1] == '<' {
                order.push((tokens[0], tokens[2]))
            }  else {
                order.push((tokens[2], tokens[0]))
            }
        }
        parsed.push(order)

    }

    parsed
}

#[cfg(test)]
mod tests {

    use std::assert_eq;

use super::*;

    const P1EXAMPLE: &str = "4<3 2<5 3>1 1>2 1<5 4<1 3>2 4<2 3>5 4<5
4>1 2>1 3>2 1<5 4>5 2<5 3>1 4>3 2<4 5<3
5>1 5>2 4>1 2<4 3>2 3<4 1>2 3>5 1<3 4>5";

    const P2EXAMPLE: &str = "2<5 3>1 1>2 1<5 4<1 3>2 4<2 3>5 4<5
2>1 3>2 1<5 4>5 2<5 3>1 4>3 2<4 5<3
5>1 5>2 4>1 3>2 3<4 1>2 3>5 1<3 4>5";

    const P3EXAMPLE: &str = "3>1 1>2 1<5 4<2 3>5
2>1 2<5 3>1 4>3 2<4 5<3
5>1 3<4 1>2 3>5";

    #[test]
    fn test_part1() {
        let parsed = parse_data(P1EXAMPLE);
        for (input, expected) in [
            (parsed[0].clone(), 35124),
            (parsed[1].clone(), 43521),
            (parsed[2].clone(), 43512)
        ] {
            assert_eq!(part2_single_line(&input), expected);
        }

        assert_eq!(part1(&parsed), 122157);
        
    }


    #[test]
    fn test_part2() {
        let parsed = parse_data(P2EXAMPLE);
        for (input, expected) in [
            (parsed[0].clone(), 35124),
            (parsed[1].clone(), 43521),
            (parsed[2].clone(), 43512)
        ] {
            assert_eq!(part2_single_line(&input), expected);
        }

        assert_eq!(part1(&parsed), 122157);
        
    }

    #[test]
    fn test_part3() {
        let parsed = parse_data(P3EXAMPLE);
        for (input, expected) in [
            (parsed[0].clone(), 35124),
            (parsed[1].clone(), 43521),
            (parsed[2].clone(), 43512)
        ] {
            assert_eq!(part2_single_line(&input), expected);
        }

        assert_eq!(part1(&parsed), 122157);
        
    }

}
