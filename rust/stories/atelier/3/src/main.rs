use std::{collections::HashMap, error::Error, unimplemented};

use aochelpers::{Coordinate, get_everybodycodes_input};

#[derive(Debug, Clone, PartialEq, Eq)]
struct StitchPattern {
    dimensions: Coordinate<usize>,
    horizontal_stitches: Vec<usize>,
    vertical_stitches: Vec<usize>,
}

impl StitchPattern {
    fn enclosed_square(&self, loc: &Coordinate<usize>) -> bool {        
        self.has_top_stitch(loc) && self.has_left_stitch(loc) && self.has_bottom_stitch(&loc) && self.has_right_stitch(&loc)
    }

    fn has_top_stitch(&self, loc: &Coordinate<usize>) -> bool {
        let x_offset = self.horizontal_stitches[loc.y % self.horizontal_stitches.len()];
        (loc.x + x_offset) % 2 == 0
    }

    fn has_left_stitch(&self, loc: &Coordinate<usize>) -> bool {
        let y_offset = self.vertical_stitches[loc.x % self.vertical_stitches.len()];
        (loc.y + y_offset) % 2 == 0
    }

    fn has_right_stitch(&self, loc: &Coordinate<usize>) -> bool {
        self.has_left_stitch(&(*loc + Coordinate{x:1, y:0}))
    }

    fn has_bottom_stitch(&self, loc: &Coordinate<usize>) -> bool {
        self.has_top_stitch(&(*loc + Coordinate{x:0, y:1}))
    }
}

fn parse_data(data: &str) -> StitchPattern {
    let mut pattern = StitchPattern{ dimensions: Coordinate { x: 0, y: 0 }, horizontal_stitches: vec![], vertical_stitches: vec![]};
    for line in data.lines() {
        let mut sections = line.split('=');
        let label = sections.next().unwrap_or_default();
        let value = sections.next().unwrap_or_default();
        match label {
            "width" => {
                pattern.dimensions.x = value.parse::<usize>().unwrap_or_default();
            }, 
            "height" => {
                pattern.dimensions.y = value.parse::<usize>().unwrap_or_default();
            }
            "horizontal-offsets" => {
                pattern.horizontal_stitches = value.chars().map(|c| c.to_digit(10).unwrap() as usize).collect();
            }
            "vertical-offsets" => {
                pattern.vertical_stitches = value.chars().map(|c| c.to_digit(10).unwrap() as usize).collect();
            }
            _ => unimplemented!()
        }
    }

    pattern
}

fn part1(pattern: &StitchPattern) -> usize {
    let mut result = 0;
    for y in 0..pattern.dimensions.y {
        for x in 0..pattern.dimensions.x {
            if pattern.enclosed_square(&Coordinate { x, y }) {
                result +=1;
            }
        }
    }
    result
}

fn part2(pattern: &StitchPattern) -> usize {

    let mut region_toggle;
    let mut line_start = false;
    let mut region_counts: HashMap<bool, usize> = HashMap::new();
    let mut row_counts: HashMap<bool, usize> = HashMap::new();
    let mut y = 0;
    let x_bound = pattern.vertical_stitches.len() * 2;
    let y_bound  = pattern.horizontal_stitches.len() * 2;
    while y < pattern.dimensions.y {
        if y == y_bound {
            let multiplier = pattern.dimensions.y / y_bound;
                *region_counts.entry(true).or_default() *= multiplier;
                *region_counts.entry(false).or_default() *= multiplier;

                y *= multiplier;
        } 
        if pattern.has_top_stitch(&Coordinate { x: 0, y }) {
            line_start = !line_start;
        }
        region_toggle = line_start;

        let mut x = 0; 
        *row_counts.entry(true).or_default() = 0;
        *row_counts.entry(false).or_default() = 0;

        while x < pattern.dimensions.x {
            if x == x_bound {
                *row_counts.entry(true).or_default() *= pattern.dimensions.x   / x_bound;
                *row_counts.entry(false).or_default() *= pattern.dimensions.x  / x_bound;
                x *= pattern.dimensions.x / x_bound;
            }
            if x > 0 && pattern.has_left_stitch(&Coordinate { x, y }) {
                region_toggle = ! region_toggle;
            }
            if pattern.enclosed_square(&Coordinate { x, y }) {
                *row_counts.entry(region_toggle).or_default() +=1;
            }
            x +=1;
        } 

        *region_counts.entry(true).or_default() += row_counts.get(&true).unwrap_or(&0);
        *region_counts.entry(false).or_default() += row_counts.get(&false).unwrap_or(&0);
        y += 1;
    }
    *region_counts.values().max().unwrap_or(&0)
}

fn main() -> Result<(), Box<dyn Error>> {
    let p1_data = parse_data(&get_everybodycodes_input(3, 4, 1)?);
    println!("Part 1: {}", part1(&p1_data));
    let p2_data = parse_data(&get_everybodycodes_input(3, 4, 2)?);
    println!("Part 2: {}", part2(&p2_data));
    let p3_data = parse_data(&get_everybodycodes_input(3, 4, 3)?);
    println!("Part 3: {}", part2(&p3_data));
    Ok(())
}


#[cfg(test)]
mod tests {

    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "width=30
height=10
horizontal-offsets=10011
vertical-offsets=11011";

    const P2TESTDATA1: &str = "width=40
height=12
horizontal-offsets=11100
vertical-offsets=001101";

    const P2TESTDATA2: &str = "width=100
height=70
horizontal-offsets=111101111101101111000100100110
vertical-offsets=110100001110111011101000001111";

    #[test]
    fn test_parser() {
        assert_eq!(parse_data(P1TESTDATA), StitchPattern{
            dimensions: Coordinate { x: 30, y: 10 },
            horizontal_stitches: vec![1,0,0,1,1],
            vertical_stitches: vec![1,1,0,1,1]
        });
    }

    #[test]
    fn test_p1() {
        let pattern = parse_data(P1TESTDATA);
        assert!(!pattern.enclosed_square(&Coordinate { x: 0, y: 0}));
        assert!(pattern.enclosed_square(&Coordinate { x: 0, y: 1}));
        assert!(pattern.enclosed_square(&Coordinate { x: 4, y: 1}));
        assert_eq!(part1(&pattern), 27)
    }


    #[test]
    fn test_p2_t0() {
        let pattern = parse_data(P1TESTDATA);
        assert_eq!(part2(&pattern), 15);
    }

    #[test]
    fn test_p2_t1() {
        let pattern = parse_data(P2TESTDATA1);
        assert_eq!(part2(&pattern), 7);
    }

    #[test]
    fn test_p2_t2() {
        let pattern = parse_data(P2TESTDATA2);
        assert_eq!(part2(&pattern), 269);
    }
}