use std::collections::{HashMap, HashSet, VecDeque};

use crate::utils;

fn parse_adjacency() -> HashMap<u32, HashSet<u32>>
{
    let mut adjacency: HashMap<u32, HashSet<u32>> = HashMap::new();

    if let Ok(lines) = utils::read_lines("src/day6/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                if line.is_empty()
                {
                    continue;
                }

                let (id, connections) = line.split_once('-').unwrap();
                let id: u32 = id.parse().unwrap();

                for connection in connections.split(',')
                {
                    let connection: u32 = connection.parse().unwrap();

                    adjacency.entry(id).or_default().insert(connection);
                    adjacency.entry(connection).or_default().insert(id);
                }
            }
        }
    }

    adjacency
}

fn bfs_distances(adjacency: &HashMap<u32, HashSet<u32>>, start: u32) -> HashMap<u32, i32>
{
    let mut distances: HashMap<u32, i32> = HashMap::new();
    distances.insert(start, 0);

    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(start);

    while let Some(current) = queue.pop_front()
    {
        let distance = distances[&current];

        for neighbor in &adjacency[&current]
        {
            if distances.contains_key(neighbor)
            {
                continue;
            }

            distances.insert(*neighbor, distance + 1);
            queue.push_back(*neighbor);
        }
    }

    distances
}

pub fn part1()
{
    let adjacency = parse_adjacency();

    // On a grid only the four corners have exactly two connections.
    let corners: Vec<u32> = adjacency.iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(corners.len(), 4);

    let corner = corners[0];
    let distances_from_corner = bfs_distances(&adjacency, corner);

    // The farthest light from a corner is the opposite corner, two sides away.
    let side_minus_one: i32 = (*distances_from_corner.values().max().unwrap() + 1) / 2;

    // Another corner exactly one side away is adjacent to the first.
    let adjacent_corner = *corners.iter()
        .find(|&&other| other != corner && distances_from_corner[&other] == side_minus_one)
        .unwrap();
    let distances_from_adjacent_corner = bfs_distances(&adjacency, adjacent_corner);

    // From the first corner the distance is x + y; from the adjacent corner it
    // is (side - 1 - x) + y. Solving the two gives the grid coordinates.
    let center = adjacency.iter()
        .map(|(id, _)| {
            let x = (distances_from_corner[id]
                - distances_from_adjacent_corner[id]
                + side_minus_one) / 2;
            let y = distances_from_corner[id] - x;
            (*id, x, y)
        })
        .filter(|&(_, x, y)| x >= 0 && y >= 0 && x <= side_minus_one && y <= side_minus_one)
        .find(|&(_, x, y)| x == side_minus_one / 2 && y == side_minus_one / 2)
        .unwrap();

    println!("Part 1: {}", center.0);
}

pub fn part2()
{

}
