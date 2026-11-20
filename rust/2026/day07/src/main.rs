use std::{collections::{HashMap}, error::Error, println};

use aochelpers::get_everybodycodes_input;

#[derive(Debug, PartialEq, Eq, Clone)]
struct Cloud {
    id: i64,
    connections: Vec<i64>,
    power: i64
}

fn main() -> Result<(), Box<dyn Error>> {
    let p1_data = parse_data(&get_everybodycodes_input(7, 2026, 1)?);
    println!("Part 1: {}", part1(p1_data, 5));
    let p2_data: HashMap<i64, Cloud> = parse_data(&get_everybodycodes_input(7, 2026, 2)?);
    println!("Part 2: {}", part1(p2_data, 10));
    let p3_data: HashMap<i64, Cloud> = parse_data(&get_everybodycodes_input(7, 2026, 3)?);
    println!("Part 3: {}", part3(p3_data, 1000000));

    Ok(())
}

fn part1(mut clouds: HashMap<i64, Cloud>, impulse_strength: i64) -> i64 {
    let starting_cloud = {
        let mut candidate = 0;
        let mut max_connections = 0;
        for cloud in clouds.values() {
            if cloud.connections.len() > max_connections {
                candidate = cloud.id;
                max_connections = cloud.connections.len()
            }
        }
        candidate
    };
    let mut round_clouds = HashMap::from([(starting_cloud,1)]);
    for round in (1..=impulse_strength).rev() {
        let mut next_clouds = HashMap::new();
        for (id, multiplier) in round_clouds.iter() {
            clouds.entry(*id).and_modify(|c| c.power += round * multiplier);
            clouds.get(id).unwrap().connections.iter().for_each(|n| *next_clouds.entry(*n).or_default() += multiplier);
        }
        round_clouds = next_clouds;
    }

    clouds.values().map(|c| c.power).sum()
}

fn part3(clouds:  HashMap<i64, Cloud>, threshold: i64) -> i64{

    clouds.keys().map(|c| exploding_clouds(clouds.clone(), *c, threshold)).max().unwrap()

}


fn exploding_clouds(mut clouds: HashMap<i64, Cloud>, starting_cloud: i64, threshold: i64) -> i64 {
    let mut round_clouds = HashMap::from([((starting_cloud, 10), 1)]);
    while !round_clouds.is_empty() {
        let mut next_round_clouds: HashMap<(i64, i64), i64> = HashMap::new();
        for ((target, strength), pulses) in round_clouds.iter() {
            if !clouds.contains_key(target) {
                continue;
            }
            clouds.entry(*target).and_modify(|e| e.power += strength * pulses);
            if *strength > 1 {
                clouds.get(target).unwrap().connections.iter().for_each(|n| *next_round_clouds.entry((*n, *strength -1)).or_default() += pulses);
            }
        }
        let to_explode = clouds.values().filter(|c| c.power >= threshold).map(|c| c.id).collect::<Vec<_>>();
        for cloud in to_explode {
            for target in clouds.get(&cloud).unwrap().connections.iter() {
                 *next_round_clouds.entry((*target, 10)).or_default() += 1;
            }
            clouds.remove(&cloud);
        }
        round_clouds = next_round_clouds;

    }

  clouds.values().map(|c| c.power).sum()
}


fn parse_data(data: &str) -> HashMap<i64, Cloud> {
    let mut clouds = HashMap::new();
    for line in data.lines() {
        let mut sections = line.split(",")
            .map(|s| s.split("=").last()
                    .unwrap()
                    .parse::<i64>()
                    .expect("Field was non-numeric"));

        let cloud = Cloud{id: sections.next().expect("No Id field"),
                                    power: sections.next().expect("No Power field"),
                                connections: sections.collect()};
        clouds.insert(cloud.id, cloud);
    }

    clouds
}


#[cfg(test)]
mod tests {
    use std::assert_eq;

    use super::*;

    const P1TESTDATA: &str = "id=1, energy=5, connections=2,5,7
id=2, energy=9, connections=6,7
id=3, energy=3, connections=4
id=4, energy=8, connections=3
id=5, energy=1, connections=6,7
id=6, energy=7, connections=1,7
id=7, energy=6, connections=5";

    const P2TESTDATA: &str = "id=1, energy=5, connections=2,3,5,7
id=2, energy=9, connections=1,3,4,5,6,7
id=3, energy=3, connections=1,2,4,6,7
id=4, energy=8, connections=1,2,7
id=5, energy=1, connections=2,3,4,6
id=6, energy=7, connections=1,2,3,4
id=7, energy=6, connections=1,2,4,6";

    #[test]
    fn test_parser() {
        let clouds = parse_data(P1TESTDATA);
        assert_eq!(clouds.get(&6), Some(&Cloud{id:6, power: 7, connections: vec![1,7]}));

        assert_eq!(part1(clouds, 5), 102);
    }
    
    #[test]
    fn test_part2a() {
        let clouds: HashMap<i64, Cloud> = parse_data(P1TESTDATA);
        assert_eq!(clouds.get(&6), Some(&Cloud{id:6, power: 7, connections: vec![1,7]}));

        assert_eq!(part1(clouds, 10), 1316);
    }

    #[test]
    fn test_part2b() {
        let clouds: HashMap<i64, Cloud> = parse_data(P2TESTDATA);
        assert_eq!(part1(clouds, 10), 1214633);
    }

    #[test]
    fn test_part3() {
        let clouds: HashMap<i64, Cloud> = parse_data(P1TESTDATA);
        assert_eq!(exploding_clouds(clouds.clone(), 2, 100), 187);
        assert_eq!(part3(clouds, 100), 187);
    }

}