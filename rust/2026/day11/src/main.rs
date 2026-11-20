use std::{collections::VecDeque, error::Error, println};

use aochelpers::get_everybodycodes_input;

// Adjacency list indexed by 1-based node id; index 0 is an unused empty slot.
type Ring = Vec<Vec<usize>>;

fn main() -> Result<(), Box<dyn Error>> {
    let (portal_ring, _) = parse_data(&get_everybodycodes_input(11, 2026, 1)?, 1);
    println!("Part 1: {}", part1(&portal_ring));

    let (portal_ring, initial_strain) = parse_data(&get_everybodycodes_input(11, 2026, 2)?, 3);
    println!("Part 2: {}", initial_strain - part2_evaluate_candidates(&portal_ring));

    let (portal_ring, initial_strain) = parse_data(&get_everybodycodes_input(11, 2026, 3)?, 3);
    println!("Part 3: {}", initial_strain - part3_evaluate_candidates(&portal_ring));


    Ok(())
}

fn part1(portal_ring: &Ring) -> usize {
    let n = portal_ring.len() - 1;
    (n / 2).pow(2) * n - total_strain(portal_ring)
}

fn part2_evaluate_candidates(portal_ring: &Ring) -> usize {
    let n = portal_ring.len() - 1;
    let mut ring = portal_ring.clone();
    let mut best = usize::MAX;
    for left in 1..=(n - 1) {
        for right in left + 1..=n {
            ring[left].push(right);
            ring[right].push(left);
            best = best.min(total_strain(&ring));
            ring[left].pop();
            ring[right].pop();
        }
    }
    best
}

fn part3_evaluate_candidates(portal_ring: &Ring) -> usize {
    let n = portal_ring.len() - 1;
    let mut ring = portal_ring.clone();
    let mut best = usize::MAX;
    let pair_arragements = gen_pairs(&[0,1,2,3,4,5,6,7]);
    for initial_placement in 0..(n / 8) {
        let placements = (0..=7).map(|i| i * (n / 8) + initial_placement + 1).collect::<Vec<_>>();
        for pair_set in pair_arragements.iter() {
            for (left, right) in pair_set {
                ring[placements[*left]].push(placements[*right]);
                ring[placements[*right]].push(placements[*left]);
            }
            best = best.min(total_strain(&ring));
            for (left, right) in pair_set {
                ring[placements[*left]].pop();
                ring[placements[*right]].pop();
            }
        }
    }
    best
}

fn gen_pairs(items: &[usize]) -> Vec<Vec<(usize, usize)>> {
    let Some((&first, rest)) = items.split_first() else {
        return vec![vec![]];
    };
    let mut out = Vec::new();
    for i in 0..rest.len() {
        let mut remaining = rest.to_vec();
        let partner = remaining.remove(i);
        for mut tail in gen_pairs(&remaining) {
            tail.push((first, partner));
            out.push(tail);
        }
    }
    out
}

// Sum of BFS distances from every node to every other node.
fn total_strain(portal_ring: &Ring) -> usize {
    let mut dist = vec![usize::MAX; portal_ring.len()];
    let mut queue = VecDeque::with_capacity(portal_ring.len());
    (1..portal_ring.len())
        .map(|i| distances_from_point(portal_ring, i, &mut dist, &mut queue))
        .sum()
}

fn distances_from_point(portal_ring: &Ring, point: usize, dist: &mut [usize], queue: &mut VecDeque<usize>) -> usize {
    dist.fill(usize::MAX);
    queue.clear();
    dist[point] = 0;
    queue.push_back(point);
    let mut total = 0;
    while let Some(p) = queue.pop_front() {
        let d = dist[p];
        total += d;
        for &next_step in &portal_ring[p] {
            if dist[next_step] == usize::MAX {
                dist[next_step] = d + 1;
                queue.push_back(next_step);
            }
        }
    }
    total
}


fn parse_data(data: &str, link_length: usize) -> (Ring, usize) {
    let mut lines = data.lines();
    let ring_max = lines.next().unwrap().split_ascii_whitespace().last().unwrap_or_default().parse::<usize>().unwrap();
    let mut portal_ring: Ring = vec![Vec::new(); ring_max + 1];
    for i in 0..ring_max {
        for link_len in 1..=link_length {
            portal_ring[i + 1].push((i + ring_max - link_len).rem_euclid(ring_max) + 1);
            portal_ring[i + 1].push((i + link_len).rem_euclid(ring_max) + 1);
        }
    }
    let baseline_strain = total_strain(&portal_ring);
    for shortcut in lines {
        if shortcut.is_empty() {
            continue;
        }
        let nums = shortcut.split_ascii_whitespace().map(|v| v.parse::<usize>().expect("Couldn't parse")).collect::<Vec<_>>();
        portal_ring[nums[0]].push(nums[1]);
        portal_ring[nums[1]].push(nums[0]);
    }

    (portal_ring, baseline_strain)

}


#[cfg(test)]
mod tests {
    use std::assert_eq;

use super::*;
    const P1TESTDATA: &str = "portals: 10

5 10
2 7";

    const P3TESTDATA: &str = "portals: 32

1 10
20 30
15 29
13 10";

    const P3TESTDATA2: &str = "portals: 64

1 40
3 35
5 42
7 50";

    #[test]
    fn test_parser() {
        assert_eq!(parse_data(P1TESTDATA, 1), (vec![
            vec![],
            vec![10,2],
            vec![1,3,7],
            vec![2,4],
            vec![3,5],
            vec![4,6,10],
            vec![5,7],
            vec![6,8,2],
            vec![7,9],
            vec![8,10],
            vec![9,1,5]
        ], 250));
    }

    #[test]
    fn test_p1_node_results() {
        let (portal_ring, _) = parse_data(P1TESTDATA, 1);
        assert_eq!(part1(&portal_ring), 60);
    }

    #[test]
    fn test_p2_node_results() {
        let (portal_ring, route_sum) = parse_data(P1TESTDATA, 3);
        assert_eq!(route_sum, 120);
        let adjusted_portal_sum = part2_evaluate_candidates(&portal_ring);
        assert_eq!(adjusted_portal_sum, 114);
        assert_eq!(route_sum - adjusted_portal_sum, 6);
    }

    #[test]
    fn test_p3_node_results() {
        let (portal_ring, route_sum) = parse_data(P3TESTDATA, 3);
        assert_eq!(route_sum, 3072);
        let adjusted_portal_sum = part3_evaluate_candidates(&portal_ring);
        assert_eq!(adjusted_portal_sum, 2218);
    }

    #[test]
    fn test_p3_node_results_2() {
        let (portal_ring, route_sum) = parse_data(P3TESTDATA2, 3);
        assert_eq!(route_sum, 23232);
        let adjusted_portal_sum = part3_evaluate_candidates(&portal_ring);
        assert_eq!(adjusted_portal_sum, 13598);
    }
}
