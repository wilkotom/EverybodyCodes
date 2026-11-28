use std::error::Error;

use aochelpers::get_everybodycodes_input;

fn main() -> Result<(), Box<dyn Error>> {
    let data = get_everybodycodes_input(18, 2026, 1)?;
    let parsed = parse_data(&data);
    println!("Part 1: {}", solve(&parsed));
    let data = get_everybodycodes_input(18, 2026, 2)?;
    let parsed = parse_data(&data);
    println!("Part 2: {}", solve(&parsed));
    let data = get_everybodycodes_input(18, 2026, 3)?;
    let parsed = parse_data(&data);
    println!("Part 3: {}", solve(&parsed));
    Ok(())
}

fn solve(key: &[(usize, usize, usize)]) -> usize {
    let mut left_maxima = Vec::new();
    let mut left_max = 0;
    for entry in key {
        left_max = left_max.max(entry.2);
        left_maxima.push(left_max);
    }
    let mut right_maxima = vec![0; key.len()];
    let mut right_max = 0;
    for i in (0..key.len()).rev() {
        let right = key[i].2;
        right_max = right_max.max(right);
        right_maxima[i] = right_max;
    }
    let mut filling_needed = key.iter().map(|(x1,x2,h)| (x2 - x1 +1) * h).sum();
    for i in 0..key.len() {
        let fill_height = left_maxima[i].min(right_maxima[i]);
        if key[i].2 < fill_height {
            filling_needed += ((key[i].1 - key[i].0) +1) * (fill_height - key[i].2);
        }
    }

    filling_needed
}


fn parse_data(data: &str) -> Vec<(usize, usize, usize)> {
    
    let mut results = Vec::new();
    let mut last_index=0;
    for line in data.lines() {
        let mut numbers = line.split_ascii_whitespace().map(|n| n.split('=').last().unwrap().parse::<usize>().unwrap());
        let index = numbers.next().unwrap();
        let height = numbers.next().unwrap();
        let width = numbers.next().unwrap_or(1);
        if last_index != index &&  index - last_index > 1{
            results.push((last_index +1, index -1, 0));
        }
        results.push((index, index + width -1, height));
        last_index = index + width -1;
    }
    results
}


#[cfg(test)]
mod tests {
    use super::*;

    const P1TESTDATA: &str = "x=0 y=5
x=5 y=7
x=6 y=8
x=7 y=1
x=8 y=3
x=10 y=6
x=15 y=3
x=18 y=4";

    const P2TESTDATA: &str = "x=0 y=5 width=1
x=1 y=4 width=3
x=5 y=3 width=2
x=7 y=9 width=1
x=8 y=8 width=1
x=9 y=9 width=3
x=12 y=3 width=1
x=16 y=7 width=1
x=19 y=3 width=5
x=25 y=5 width=1
x=29 y=1 width=2
x=31 y=6 width=1";

    #[test]
    fn test_parser(){ 

        let intervals = parse_data(P1TESTDATA);
        assert_eq!(intervals, vec![(0,0,5), (1,4,0), (5,5,7), (6,6,8), (7,7,1),(8,8,3),(9,9,0),(10,10,6),(11,14,0),(15,15,3),(16,17,0),(18,18,4)]);

        let intervals = parse_data(P2TESTDATA);
        assert_eq!(intervals, vec![(0,0,5), (1,3,4), (4,4,0),(5,6,3), (7,7,9),(8,8,8),(9,11,9),(12,12,3),(13,15,0),(16,16,7),(17,18,0),(19,23,3),(24,24,0),(25,25,5),(26,28,0),(29,30,1),(31,31,6)]);


    }

    #[test]
    fn test_part1(){ 
        let intervals = vec![(0,0,5), (1,4,0), (5,5,7), (6,6,8), (7,7,1),(8,8,3),(9,9,0),(10,10,6),(11,14,0),(15,15,3),(16,17,0),(18,18,4)];
        assert_eq!(solve(&intervals), 96);
    }


    #[test]
    fn test_part2(){ 
        let intervals = parse_data(P2TESTDATA);
        assert_eq!(solve(&intervals), 205);
    }
}
