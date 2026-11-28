use std::{collections::HashSet, error::Error};

use aochelpers::get_everybodycodes_input;

fn main() -> Result<(), Box<dyn Error>> {
    let p1data: String = get_everybodycodes_input(16, 2026, 1)?;
    println!("Part 1: {}", part1(p1data.chars().collect()));
    let p2data: String = get_everybodycodes_input(16, 2026, 2)?;
    println!("Part 2: {}", part2(&p2data.chars().collect::<Vec<_>>().clone(), 10));
    let p3data: String = get_everybodycodes_input(16, 2026, 3)?;
    println!("Part 3: {}", part2(&p3data.chars().collect::<Vec<_>>().clone(), 100));

    
    Ok(())
}

fn part1(mut shades: Vec<char>) -> usize {

    let mut left_pointer = 0;
    let mut swap_count = 0;

    while left_pointer < shades.len() -2 {
        while shades[left_pointer] == shades[left_pointer +1] && left_pointer < shades.len() -2{
            left_pointer +=1;
        }
        let mut right_pointer = shades.len() -1;
        while shades[right_pointer] != shades[left_pointer] && right_pointer > left_pointer {
            right_pointer -=1;
        }
        if right_pointer == shades.len() || right_pointer - left_pointer <2{
            left_pointer +=1;
            continue;
        }
        let mut new_left = left_pointer +1;
        while right_pointer > new_left {
            shades.swap(new_left, right_pointer);
            right_pointer -=1 ;
            new_left +=1;
        }
        swap_count +=1;
    }
    swap_count
}


fn part2(shades: &[char], repeats: usize) -> usize {

    let expanded_shades = shades.iter().cycle().take(shades.len() * repeats).copied().collect();
    not_actually_swapping(expanded_shades)
}

fn not_actually_swapping(mut shades: Vec<char>) -> usize {
    let mut moved_blocks = 0;
    
    for _ in 0..3 {
        let mut still_to_sort = Vec::new();
        let current_letter = shades[0];
        let mut left_pointer = 0; 
        let mut right_pointer = shades.len() -1;
        while left_pointer < right_pointer {
            while left_pointer < right_pointer && shades[left_pointer] == current_letter {
                left_pointer +=1;
            }
            while right_pointer > left_pointer && shades[right_pointer] != current_letter {
                still_to_sort.push(shades[right_pointer]);
                right_pointer -=1;
            }
            if right_pointer > left_pointer {
                moved_blocks += (right_pointer - left_pointer) +1;
            }

            while right_pointer > left_pointer && shades[right_pointer] == current_letter {
                right_pointer -= 1;
            }
            while left_pointer <= right_pointer && shades[left_pointer] != current_letter {
                still_to_sort.push(shades[left_pointer]);
                left_pointer += 1;
            }
            if right_pointer > left_pointer {
                moved_blocks += (right_pointer - left_pointer) +1;
            }
        }
        shades = still_to_sort;
        shades.reverse();
    }
    moved_blocks
}




#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let input = "RRGGBBGRRGGBBG".chars().collect();
        assert_eq!(part1(input), 3);
        let input = "BBRGGRRGBBRGGBRGBBRRBRRRBGGRRRBGBGGBBRGGRRGBBRGGBRGBBRRBRRRBGGRRRBGBGG".chars().collect();
        assert_eq!(part1(input), 26);
    }


    #[test]
    fn test_p2() {
        let input = "RRYGYBYG".chars().collect::<Vec<_>>().clone();
        assert_eq!(part2(&input, 10), 1053);
        let input = "RRYGGYBBYG".chars().collect::<Vec<_>>().clone();
        assert_eq!(part2(&input, 100), 135154);

    }   

    }
