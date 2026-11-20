use std::{collections::HashMap, error::Error, println, unimplemented, unreachable};

use aochelpers::get_everybodycodes_input;


#[derive(Debug)]
struct Branch {
    length: usize,
    growth: usize,
    limit: usize,
    left: Option<Box<Branch>>,
    right: Option<Box<Branch>>,
}


impl Branch{

    fn grow (&mut self) {
        if let Some(left) = &mut self.left {
            left.grow()
        } 
        if let Some(right) = &mut self.right {
            right.grow()
        } 
        self.length += 1;
        if self.length == self.growth {
            self.length /= 2;
            let new_left = Branch{length: self.length, growth: self.growth, limit: self.limit, left: self.left.take(), right: self.right.take()};
            let new_right = Branch{length: 1, growth: self.growth, limit: self.limit, left: None, right: None};
            self.left = Some(Box::new(new_left));
            self.right = Some(Box::new(new_right));
        }
    }

    fn len(&self) -> usize {

        self.length + 
            if let Some(left) = &self.left {left.len() + 1} else {0} +
            if let Some(right) = &self.right {right.len()} else {0}
        
    }

    fn leaves(&self) -> usize {

        match (&self.left, &self.right) {
            (None, None) => 1,
            (None, Some(_)) | (Some(_), None) => unimplemented!(),
            (Some(l), Some(r)) => l.leaves() + r.leaves()
        }
        
    }


    fn new(growth: usize, limit: usize) -> Self {
        Branch { length: 0, growth, limit, left: None, right: None }
    }

}

fn main() -> Result<(), Box<dyn Error>> {
    let mut branches = parse_data(&get_everybodycodes_input(9, 2026, 1)?);
    println!("Part 1: {}", part1(&mut branches));
    let mut branches = parse_data(&get_everybodycodes_input(9, 2026, 2)?);
    println!("Part 2: {}", part2(&mut branches));
    let mut branches = parse_data(&get_everybodycodes_input(9, 2026, 3)?);
    println!("Part 3: {}", part2(&mut branches));

    Ok(())
}

fn part1(branches: &mut [Branch]) -> usize {
    let mut cycles = 0;
    for branch in branches {
        while branch.len() < branch.limit {
            branch.grow();
            cycles +=1;
        }
    }
    cycles
}

fn part2(branches: &mut [Branch]) -> usize {
    branches.iter().map(|b| p3_single_branch(b.growth, b.limit)).sum()
}


fn p3_single_branch(growth: usize, limit: usize) -> usize {
    // number of leaves == number of times we've branched
    let mut leaves = 1;
    let mut time_elapsed = 1;
    // We have a single branch of length 0
    let mut branches = HashMap::from([(1,1)]);
    while leaves < limit {
        let mut next_branches = HashMap::new();
        let time_skip = growth - branches.keys().max().expect("No branches");
        time_elapsed += time_skip;
        for (length, count) in branches.iter() {
            if length + time_skip == growth {
                *next_branches.entry(growth / 2).or_default() += 2*count;
                *next_branches.entry(1).or_default() += count;
                leaves += count
            } else {
                *next_branches.entry(length + time_skip).or_default() += count;
            }
        }
        branches = next_branches;
    }

    time_elapsed

}

fn parse_data(data: &str) -> Vec<Branch> {
    let mut branches = Vec::new();
    for line in data.lines() {
        let mut values = line.split(",").skip(1).map(|e| e.split('=').next_back().expect("Didn't find equals sign").parse().expect("Not an usize"));
        branches.push(Branch::new(values.next().expect("No value found"), values.next().expect("No value found")));
    }
    branches
}

#[cfg(test)]
mod tests{

    use std::assert_eq;

use super::*;
    const P1TESTDATA: &str = "id=1, growth=3, limit=10
id=2, growth=5, limit=20
id=3, growth=7, limit=30";

    #[test]
    fn test_p1() {
        let mut branches = parse_data(P1TESTDATA);
        assert_eq!(part1(&mut branches), 27);
    }

    #[test]
    fn test_p2() {
        let mut branches = parse_data(P1TESTDATA);
        assert_eq!(part2(&mut branches), 42);
    }


    #[test]
    fn test_p3_sb() {
        assert_eq!(p3_single_branch(3,10), 7);
        assert_eq!(p3_single_branch(5,20), 14);
        assert_eq!(p3_single_branch(7,30), 21);

    }
}