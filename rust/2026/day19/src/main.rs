use std::{collections::HashMap, error::Error};
use itertools::{self, Itertools};
use aochelpers::get_everybodycodes_input;

fn main() -> Result<(), Box<dyn Error>> {
    let data = get_everybodycodes_input(19,2026, 1)?;
    let mut sections = data.split("\n\n");
    let left = sections.next().unwrap();
    let right = sections.next().unwrap();
    println!("Part 1: {}", part1(left, right));


    let data = get_everybodycodes_input(19,2026, 2)?;
    let mut sections = data.split("\n\n");
    let left = sections.next().unwrap();
    let right = sections.next().unwrap();
    println!("Part 2: {}", part2(left, right));

    let data = get_everybodycodes_input(19,2026, 3)?;
    let mut sections = data.split("\n\n");
    let left = sections.next().unwrap();
    println!("Part 3: {}", part3(left));
    Ok(())
}

fn part1(left: &str, right: &str) -> usize {
    let mut counts: HashMap<char, usize> = HashMap::new();

    for (l,r) in left.chars().zip(right.chars()) {
        if l == '\n' || r == '\n' {
            continue;
        }
        *counts.entry(transform(l,r, &[])).or_default() +=1;
    }

    let mut values = counts.values().collect::<Vec<_>>();
    values.sort_by(|a,b| b.cmp(a));
    values.iter().take(3).fold(1, |acc,c| acc* *c)

}

fn part2(left: &str, right: &str) -> usize {
    let mut best = 0;
    for order in ['C','M','Y','K'].iter().permutations(4) {
    
        let mut counts: HashMap<char, usize> = HashMap::new();

        for (l,r) in left.chars().zip(right.chars()) {
            if l == '\n' || r == '\n' {
                continue;
            }
            *counts.entry(transform(l, r, &order)).or_default() +=1;
        }
        let mut values = counts.values().collect::<Vec<_>>();
        values.sort_by(|a,b| b.cmp(a));
        let score = values.iter().take(3).fold(1, |acc,c| acc* *c);
        best = best.max(score);
    }

    best
}

fn part3(left: &str) -> usize {

    let mut max_possible_numbers: HashMap<char, usize> = HashMap::new();
    let mut letter_count = 0;
    for c in left.chars() {
        if c == '\n' {
            continue;
        }
        letter_count +=1;

        if c == 'K' {
            *max_possible_numbers.entry('K').or_default() +=1;
        } else {

            for possibility in all_possible_transforms(c) {
                *max_possible_numbers.entry(possibility).or_default() +=1;
            }
        }
        
    }
    let mut values = max_possible_numbers.iter().collect::<Vec<_>>();
    values.sort_by(|a,b| b.1.cmp(a.1));
    let (&max_a, &max_b) = (values[0].1, values[1].1);
    let mut best_score: usize = 0;
    // // Black squares have a fixed number - we can't increase or decrease them
    // for a in 1..=max_a { 

    // assume: there are >0 black squares
    // biggest multiple is going to involve concentrating on only 3 colours - choose the 3 that can be biggest
    let black_total = max_possible_numbers.get(&'K').unwrap();
    for a in 1..=max_a {
        let b = letter_count - (black_total + a);
        if b > max_b {
            continue;
        }
        let score = a * b * black_total;
        best_score = best_score.max(score);
    }
    for a in 1..=max_a {
        for b in 1..=max_b {
            if a+b >= letter_count -black_total {
                continue;
            }
            let c = (letter_count - black_total) - (a+b);
            let score = a * b * c;
            best_score = best_score.max(score);

        }
    }
    best_score
}

fn all_possible_transforms (c: char) -> [char;3] {

    match c {
        'C' => ['C', 'B', 'G'],
        'M' => ['M', 'B', 'R'],
        'Y' => ['Y', 'G', 'R'],
        _ => unimplemented!()
    }
}

fn transform(a: char, b: char, order: &[&char]) -> char {
    match (a,b) {
        ('C', 'C') => 'C',
        ('M', 'M') => 'M',
        ('Y', 'Y') => 'Y',
        (_, 'K') | ('K', _) => 'K',
        ('C', 'M') | ('M', 'C') => 'B',
        ('C', 'Y') | ('Y', 'C') => 'G',
        ('M', 'Y') | ('Y', 'M') => 'R',
        (c, '1') => transform(c, *order[0], order),
        (c, '2') => transform(c, *order[1], order),
        (c, '3') => transform(c, *order[2], order),
        (c, '4') => transform(c, *order[3], order),
        (_, _) => unimplemented!()
        }
}


#[cfg(test)]
mod tests {
    
    use super::*;

    const P1TESTDATA: &str = "CCCCC
MMMMM
YYYYY
KKKKK
CCMYY

CMYKC
CMYKC
CMYKC
CMYKC
CMYKC";

const P2TESTDATA: &str = "CCCCC
MMMMM
YYYYY
KKKKK
CCMYY

14231
14231
14231
14231
14231";

    const P3TEST1: &str = "CCMM
YYKK";

    const P3TEST2: &str = "CCCMMM
CCMMYY
CCCYKK
CMMYYK";

    const P3TEST3: &str = "CCCCYMMM
CCMMMYYY
CCCYYYMM
MMCCCYYY
YYYMMMCC
CCYYMMKK
MMYYCCKK
YYYCCMMM";

    #[test]
    fn test_p1() {
        let mut sections = P1TESTDATA.split("\n\n");
        let left = sections.next().unwrap();
        let right = sections.next().unwrap();
        assert_eq!(part1(left, right), 144);
    }

    #[test]
    fn test_p2() {
        let mut sections = P2TESTDATA.split("\n\n");
        let left = sections.next().unwrap();
        let right = sections.next().unwrap();
        assert_eq!(part2(left, right), 180);
    }

    #[test]
    fn test_p3() {
        let mut sections = P3TEST1.split("\n\n");
        let left = sections.next().unwrap();
        assert_eq!(part3(left),18);
    }
    #[test]
    fn test_p3_2() {
        let mut sections = P3TEST2.split("\n\n");
        let left = sections.next().unwrap();
        assert_eq!(part3(left),343);
    }

    #[test]
    fn test_p3_3() {

        assert_eq!(part3(P3TEST3),8000);
    }

}

/*
['M', 'C', 'Y', 'K']
{'M': 2, 'K': 9, 'Y': 2, 'B': 5, 'C': 1, 'R': 4, 'G': 2}
*/