use std::{cmp::Ordering::Equal, collections::HashMap, error::Error, println, todo};

use aochelpers::{get_everybodycodes_input, lcm};

#[derive(Debug, Clone, Copy)]
struct ClockHand {
    position: i64,
    step: i64,
    moves: i64
}

fn main() -> Result<(), Box<dyn Error>> {
    let (hands,diameter) = parse_data(&get_everybodycodes_input(13, 2026, 1)?);
    println!("Part 1: {}", part1(hands, diameter));
    let part2 = get_everybodycodes_input(13, 2026, 2)?
        .split("\n\n")
        .map(parse_data)
        .map(|(h,d)| part1(h, d))
        .sum::<i64>();
    println!("Part 2: {}", part2);
    let part3 = get_everybodycodes_input(13, 2026, 3)?
        .split("\n\n")
        .map(parse_data)
        .map(|(h,d)| part1(h, d))
        .sum::<i64>();
    println!("Part 3: {}", part3);
    Ok(())
}

fn part1(mut hands: Vec<ClockHand>, diameter: i64) -> i64 {
    let mut collisions = 0;
    let mut time_elapsed = 0;
    let mut seen_states: HashMap<Vec<(i64, bool)>, (i64,i64)> = HashMap::new(); // hand positions and whether it's still moving to (number of moves, number of collisions)
    while hands.iter().any(|h| h.moves - time_elapsed > 0) {
        let cache_key = hands.iter().map(|v| (v.position, v.moves < time_elapsed)).collect::<Vec<_>>();
        if let Some((previous_moves, previous_collisions)) = seen_states.get(&cache_key) {
            let cycle_period = time_elapsed - previous_moves;
            let skip_cycles = hands.iter().filter(|h| h.moves > time_elapsed).map(|h| (h.moves - time_elapsed) / cycle_period).min().unwrap();
            if skip_cycles > 1 {
                collisions += (collisions - previous_collisions) * skip_cycles;
                time_elapsed += (time_elapsed - previous_moves) * skip_cycles;
                seen_states.drain();
            }
        }
        seen_states.insert(cache_key, (time_elapsed, collisions));
        // find collisions

        for left in 0..hands.len(){
            for right in left+1..hands.len() {
                let left_step  = if hands[left].moves - time_elapsed  > 0 { hands[left].step  } else { 0 };
                let right_step = if hands[right].moves - time_elapsed > 0 { hands[right].step } else { 0 };
                // gap from left to right, measured clockwise, in 0..diameter
                let gap_before = (hands[right].position - hands[left].position).rem_euclid(diameter);
                let gap_after  = gap_before + (right_step - left_step); // not wrapped
                // they met if the gap reached 0 (or diameter) at some point during this move
                if gap_before != 0 && (gap_after <= 0 || gap_after >= diameter) {
                    collisions += 1;
                }
            }
        }
        for hand in hands.iter_mut() {
            if hand.moves - time_elapsed >0 {
                hand.position += hand.step;
                hand.position = hand.position.rem_euclid(diameter);
            }
        }
        time_elapsed +=1
    }
    collisions
}

fn parse_data(data: &str) -> (Vec<ClockHand>, i64) {
    let mut hands = Vec::new();
    let mut lines = data.lines();
    let divisions = lines.next()
        .and_then(|l|l.split_ascii_whitespace().last())
        .map(|v| v.split(":").map(|n| n.parse::<i64>().expect("Not a number")))
        .unwrap().collect::<Vec<_>>();
    let lcm = divisions.iter().fold(1, |acc, v| lcm(acc,*v));
    let directions = lines.next()
        .and_then(|l|l.split_ascii_whitespace().last())
        .map(|v| v.split(":").map(|n| if n == "CCW" {-1} else {1}))
        .unwrap().collect::<Vec<_>>();
    let current_positions =  lines.next()
        .and_then(|l|l.split_ascii_whitespace().last())
        .map(|v| v.split(":").map(|n|  n.parse::<i64>().expect("Not a number")  ))
        .unwrap().collect::<Vec<_>>();
    let remaining_seconds =  lines.next()
        .and_then(|l|l.split_ascii_whitespace().last())
        .map(|v| v.split(":").map(|n|  n.parse::<i64>().expect("Not a number")))
        .unwrap().collect::<Vec<_>>();
    for i in 0..divisions.len() {
        hands.push(ClockHand {  position: lcm / divisions[i] * current_positions[i], step: directions[i] * lcm /divisions[i] , moves: remaining_seconds[i] });
    }
    (hands, lcm)
}

#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;

    const P1TESTDATA: &str = "hands 6:8:12
direction CW:CCW:CW
current 2:4:8
move 9:7:4

hands 6:8:12
direction CW:CCW:CW
current 1:2:2
move 10:12:15

hands 6:8:12
direction CW:CCW:CW
current 1:2:2
move 10:12:20";

    #[test]
    fn test_p1() {
        let clocks = P1TESTDATA.split("\n\n").map(parse_data).collect::<Vec<_>>();
        let (hands, diameter) = &clocks[0];
        assert_eq!(part1(hands.to_vec(), *diameter), 5);
        let (hands, diameter) = &clocks[1];
        assert_eq!(part1(hands.to_vec(), *diameter), 7);
        let (hands, diameter) = &clocks[2];
        assert_eq!(part1(hands.to_vec(), *diameter), 9);
    }

    #[test]
    fn test_p2() {
        assert_eq!(P1TESTDATA.split("\n\n")
        .map(parse_data)
        .map(|(h,d)| part1(h, d))
        .sum::<i64>(), 21);
    }

}

