use std::{collections::HashMap, error::Error};

use aochelpers::get_everybodycodes_input;

#[derive(PartialEq, Eq, Clone, Copy)]
enum Operation {
    Add,
    Subtract,
}

fn main() -> Result<(), Box<dyn Error>> {
    let p1data = get_everybodycodes_input(20, 2026, 1)?;
    println!("Part 1: {}", p1data.lines().map(read_expression).sum::<usize>());
    let p2data = get_everybodycodes_input(20, 2026, 2)?;
    let p2decimal = p2data.lines().map(read_expression).sum::<usize>() as u32;
    println!("Part 2: {}", format_number(p2decimal)); 
    let p3data = get_everybodycodes_input(20, 2026, 3)?;
    let p3decimal = p3data.lines().map(part3).sum::<usize>() as u32;
    println!("Part 3: {}", format_number(p3decimal)); 
    Ok(())
}

fn count_segs(expr: &str) -> usize {
        expr.chars().map(|c| match c {
            '1' => 2,
            '2' => 5,
            '3' => 5,
            '4' => 4,
            '5' => 5,
            '6' => 6,
            '7' => 3,
            '8' => 7,
            '9' => 6,
            '0' => 6,
            'A' => 6,
            ' ' => 0,
            '-' => 1,
            '=' => 2,
            '+' => 2,
            _ => unimplemented!()
        }).sum()
}


fn read_expression(line: &str) -> usize {

    let mut operator_stack = Vec::new();
    let mut number_stack = Vec::new();
    let mut current_value = 0;
    for c in line.chars() {
        if c.is_digit(11) {
            current_value *= 11;
            current_value += c.to_digit(11).unwrap() as i32;
        } else if c == '+' {
            number_stack.push(current_value);
            current_value = 0;
            operator_stack.push(Operation::Add);
        } else if c == '-' {
            number_stack.push(current_value);
            current_value = 0;
            operator_stack.push(Operation::Subtract); 
        } else if c == '=' && let Some(op) = operator_stack.pop() {
            if op == Operation::Add {
                let prev = number_stack.pop().unwrap_or_default() + current_value;
                number_stack.push(prev);
                current_value = 0;
            } else if op == Operation::Subtract {
                let prev = number_stack.pop().unwrap_or_default() - current_value;
                number_stack.push(prev);
                current_value = 0;
            }
        }
    }

    if let Some(op) = operator_stack.pop() {
        if op == Operation::Add {
            let prev = number_stack.pop().unwrap_or_default() + current_value;
            number_stack.push(prev);
        } else if op == Operation::Subtract {
            let prev = number_stack.pop().unwrap_or_default() - current_value;
            number_stack.push(prev);
        }
    }
    if number_stack[0] == number_stack[1] {
        count_segs(line)
    } else {
        0
    }
}

fn format_number(mut number: u32) -> String {
    let mut output_digits = Vec::new();
    while number > 0 {
        let digit = number % 11;
        output_digits.push(digit);
        number /= 11;
    }
    output_digits.iter().rev().map(|&v| char::from_digit(v,11).unwrap().to_ascii_uppercase()).collect()
}

fn part3(line: &str) -> usize {
    let no_subs = read_expression(line);
    if no_subs > 0 {
        return no_subs;
    } else {
        let single = apply_single_sub(line);
        if single > 0 {
            return single;
        }
    }
    apply_two_glyph_sub(line)
    
}

fn apply_single_sub(line: &str) -> usize {
    // println!("Trying single sub for {}", line);
    let subs = [
        ('2',vec!['3']),
        ('3', vec!['2','5']),
        ('5',vec!['3']),
        ('6', vec!['9', '0', 'A']),
        ('9', vec!['6', '0', 'A']),
        ('0', vec!['6', '9', 'A']),
        ('A', vec!['6', '9', '0'])
    ];

    for (swap, substitutes) in subs.iter() {
        for swap_index in  line.chars().enumerate().filter(|(_,c)| c == swap).map(|(i,_)| i) {
            let mut new_expr = line.to_string();
            for substitute in substitutes {
                new_expr.replace_range(swap_index..swap_index+1, &substitute.to_string());
                let expr_score = read_expression(&new_expr);
                if expr_score > 0{

                    return expr_score;
                }
            }
        }
    }
    0
}

fn apply_two_glyph_sub(line: &str) -> usize {
    let removals = [
        ('6', vec!['5']),
        ('7', vec!['1']),
        ('8', vec!['6', '9', '0', 'A']),
        ('9', vec!['3', '5'] ),
        ('+',  vec!['-'])];

    for (swap, substitutes) in removals.iter() {
        for swap_index in  line.chars().enumerate().filter(|(_,c)| c == swap).map(|(i,_)| i) {
            let mut new_expr = line.to_string();
            for substitute in substitutes {
                new_expr.replace_range(swap_index..swap_index+1, &substitute.to_string());

                let expr_score = add_one_segment(&new_expr);
                if expr_score > 0{
                    return expr_score;
                }
            }
        }
    }
    0
}

fn add_one_segment(line:&str) -> usize {
    let additions  = [
        ('1', '7'),
        ('3', '9'),
        ('5', '6'),
        ('5', '9'),
        ('6', '8'),
        ('9', '8'),
        ('0', '8'),
        ('A', '8'),
        ('-', '+')
    ];
    for (swap, substitute) in additions.iter() {
        for swap_index in  line.chars().enumerate().filter(|(_,c)| c == swap).map(|(i,_)| i) {
            let mut new_expr = line.to_string();
            new_expr.replace_range(swap_index..swap_index+1, &substitute.to_string());
            let expr_score = read_expression(&new_expr);
            if expr_score > 0 {
                return expr_score;
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    const P1TESTDATA: &str = "5 - 4 = 9 - 8
2 + 1 = 3 + 0
6 + 7 = 4 + 9
1 + 2 = 3 + 4";

    const P2TESTDATA: &str = "10 + 2A = 13 + 27
98 - 54 = 76 - 32
10 + 12 = 30 - 9
20 - 10 = 5 + 5";

    const P3TEST1: &str = "1 + 1 = 5 - 1
1 + 1 = 3 - 3
0 - 1 = 1 + 7
1 + 1 = 1 - 6
1 + 1 = 2 - 1
1 + 1 = 5 + 7
1 + 4 = 9 - 9
1 + 1 = 2 + 9
1 + 1 = 1 + 2";

    const P3TESTDATA: &str = "4469 - 5934 = 1631 - 2AA7
8471 - 2276 = 4510 + 2736
A767 - 6104 = 1825 + 2538
9961 + 1140 = 5963 + 2974
9188 - 406A = 3598 + 1533
96A6 - 1606 = 4676 - 3524
9114 - 15A2 = 5258 + 2371
7023 - 2209 = 1433 + 3436
921A - 2696 = 2A91 + 3688
8492 - 2055 = 4186 + 3260
1234 + 4567 = 8901 + 2345";

    #[test]
    fn test_p1() {
        assert_eq!(P1TESTDATA.lines().map(read_expression).sum::<usize>(), 75);
    }

    #[test]
    fn test_p2() {
        assert_eq!(P2TESTDATA.lines().map(read_expression).sum::<usize>(), 122);
    }

    #[test]
    fn test_p3_simple() {
        assert_eq!(P3TEST1.lines().map(part3).sum::<usize>(), 148);
    }


    #[test]
    fn test_p3() {
        assert_eq!(P3TESTDATA.lines().map(part3).sum::<usize>(), 828);
    }

    #[test]
    fn test_p3_single_sub_sample() {
        assert_eq!(part3("3 + 4  = 8 + 1"), 24);
    }

    #[test]
    fn test_p3_two_sub_sample() {
        assert_eq!(part3("8471 - 2276 = 4510 + 2736"), 76);
    }


    #[test]
    fn test_formatting() {
        assert_eq!(format_number(10), "A".to_string());
        assert_eq!(format_number(32), "2A".to_string());
        assert_eq!(format_number(122), "101".to_string());


    }

}