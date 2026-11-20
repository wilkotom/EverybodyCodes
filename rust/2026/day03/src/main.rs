use std::error::Error;

use aochelpers::get_everybodycodes_input;


fn main() -> Result<(), Box<dyn Error>> {
    let p1_data = parse_data(&get_everybodycodes_input(3, 2026, 1)?);
    println!("Part 1: {}", p1_data.iter().map(|v| v.part1()).sum::<i64>());
    let p2_data: Vec<Vote> = parse_data(&get_everybodycodes_input(3, 2026, 2)?);
    println!("Part 2: {}", p2_data.iter().map(|v| v.part1()).sum::<i64>());
    let p3_data: Vec<Vote> = parse_data(&get_everybodycodes_input(3, 2026, 3)?);
    println!("Part 3: {}", part3(p3_data));

    Ok(())
}

fn part3(votes: Vec<Vote>) -> i64 {
    votes.iter().filter(|v| v.is_smallest_representation()).map(|v| v.part1()).sum()
}

fn parse_data(data: &str) -> Vec<Vote> {
    data.lines().map(|l| Vote::from_definition(l)).collect()
}


#[derive(Debug, PartialEq, Eq)]
struct Vote {
    weight_base: Vec<i64>,
    votes: Vec<i64>
}

impl Vote {
    
    fn part1(&self) -> i64{
        let mut score = 0;  
        for i in 0..self.votes.len() {
            score += self.votes[i] *  self.weight_base[i % self.weight_base.len()].pow(i as u32);
        }
        score
    }

    fn is_smallest_representation(&self) -> bool {
        // Brute force. Ugh.
        let ceiling = self.votes.iter().rev().fold(0,|acc, next| acc*10 + next);
        let self_answer = self.part1();
        for mut i in 1..ceiling {
            let mut next_votes = Vec::new();
            while i > 0 {
                next_votes.push(i % 10);
                i /=10;
            }
            let test_vote = Vote{weight_base: self.weight_base.clone(), votes: next_votes};
            if test_vote.part1() == self_answer {
                println!("{:?} and {:?} are equivalent", self, test_vote);
                return false
            }
        }


        true
    }

    fn from_definition(line: &str) -> Self {
        let mut sections = line.split_ascii_whitespace();
        let skip = if line.starts_with("ISO2") { 5 } else { 4 };
        let mut weight_base = sections.next().expect("First section missing").chars().skip(skip).map(|c| c.to_digit(10).expect("not a digit") as i64).collect::<Vec<_>>();
        weight_base.reverse();
        let votes = sections.next().expect("Votes section missing").chars().map(|c| c.to_digit(10).expect("not a digit") as i64).rev().collect::<Vec<_>>();
        Self{ weight_base, votes}
    }   
    
}



#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    const P3TESTDATA: &str = "ISO2-3 23
ISO2-61 149
ISO2-978 99
ISO2-5887 5923
ISO2-76988 123749
ISO2-435657 929977
ISO2-3949 870737";

    #[test]
    fn test_parsing() {
        for (definition, vote) in [
            ("ISO-3210 7654", Vote{weight_base: vec![0,1,2,3], votes: vec![4,5,6,7]}),
            ("ISO-8742 2468", Vote{weight_base: vec![2,4,7,8], votes: vec![8,6,4,2]}),
            ("ISO-1111 1111", Vote{weight_base: vec![1,1,1,1], votes: vec![1,1,1,1]}),
            ("ISO2-3 23", Vote{weight_base: vec![3], votes: vec![3,2]}),
        ] {
            assert_eq!(Vote::from_definition(definition), vote);
        }

    }

    #[test]
    fn test_part1(){
        for (vote, result) in [
            (Vote{weight_base: vec![0,1,2,3], votes: vec![4,5,6,7]}, 222),
            (Vote{weight_base: vec![2,4,7,8], votes: vec![8,6,4,2]}, 1252),
            (Vote{weight_base: vec![1,1,1,1], votes: vec![1,1,1,1]}, 4)

        ] {
            assert_eq!(vote.part1(), result);
        }
    }

    #[test]
    fn test_part2(){
        for (vote, result) in [

            (Vote{weight_base: vec![1], votes: vec![1,1,1,1]}, 4),
            (Vote{weight_base: vec![3,1], votes: vec![7,7,7]}, 77),
            (Vote::from_definition("ISO-34 140856"), 1416),
            (Vote::from_definition("ISO-789 2465112"), 1158390)

        ] {
            assert_eq!(vote.part1(), result);
        }
    }

    #[test]
    fn test_validity(){
        for (vote, result) in [

            (Vote::from_definition("ISO2-3 23"), false),
            (Vote::from_definition("ISO2-61 149"), false),
            (Vote::from_definition("ISO2-3949 870737"), false),
            (Vote::from_definition("ISO2-76988 123749 = 38826"), true),
            (Vote::from_definition("ISO2-435657 929977 = 10869"), true)
        ] {
            assert_eq!(vote.is_smallest_representation(), result);
        }
    }

    #[test]
    fn test_part3(){
        let votes  = parse_data(P3TESTDATA);
        assert_eq!(part3(votes), 50987);
    }
}