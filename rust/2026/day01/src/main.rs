use std::error::Error;

use aochelpers::get_everybodycodes_input;


fn main() -> Result<(), Box<dyn Error>>{
    let p1data = get_everybodycodes_input(1, 2026, 1)?.split(',').map(|v| v.parse::<u64>().unwrap()).collect::<Vec<_>>();
    println!("Part 1: {}", part1(&p1data));
    let p2data = get_everybodycodes_input(1, 2026, 2)?.split(',').map(|v| v.parse::<u64>().unwrap()).collect::<Vec<_>>();
    println!("Part 2: {}", part2(&p2data));
    let p3data = get_everybodycodes_input(1, 2026, 3)?.split(',').map(|v| v.parse::<u64>().unwrap()).collect::<Vec<_>>();
    println!("Part 2: {}", part3(&p3data));
    Ok(())
}


fn part1(cones: &[u64]) -> u64 {
    let mut differences = Vec::new();
    for value in cones {
        let mut square = 1;
        while square * square < *value {
            square +=1;
        }
        differences.push(square * square - value);
    }

    differences.iter().sum()

}

fn part2(cones: &[u64]) -> u64 {
    let mut differences = Vec::new();
    for value in cones {
        let mut square = 3;
        
        while 4 * (square -1) < *value  {
            square +=1;
        }
        differences.push(4 * (square -1) - value);
    }

    differences.iter().sum()

}


fn part3(cones: &[u64]) -> u64 {
    let mut differences = Vec::new();
    for value in cones {
        let mut square = 3;
        
        while square * square -1  < *value  {
            square +=2;
        }
        differences.push(square * square -1 -value);
    }

    differences.iter().sum()

}


#[cfg(test)]
mod test {
    use std::assert_eq;
    use super::*;

    #[test]
    fn test_p1() {
        assert_eq!(part1(&[3,11,12,16,24,25]), 11)
    }

    #[test]
    fn test_p2() {
        assert_eq!(part2(&[3,11,12,16,24,25]), 9)
    }

    #[test]
    fn test_p3() {
        assert_eq!(part3(&[3,11,12,16,24,25]), 61)
    }
}