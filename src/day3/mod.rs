use crate::utils;
use std::collections::HashSet;

fn find_right(map: &Vec<Vec<char>>, x: usize, y: usize) -> Option<usize>
{
    for i in x..map[y].len()
    {
        if map[y][i] == '#'
        {
            return Some(i);
        }
    }

    return None;
}

fn find_square(map: &Vec<Vec<char>>, x: usize, y: usize, length: usize) -> bool
{
    if map.len() <= y + length
    {
        return false;
    }

    if map[y].len() <= x + length
    {
        return false;
    }

    if map[y + length][x] == '#' &&
        map[y][x + length] == '#' &&
        map[y + length][x + length] == '#'
    {
        return true;
    }

    return false;
}

pub fn part1()
{
    let mut map: Vec<Vec<char>> = Vec::new();

    if let Ok(lines) = utils::read_lines("src/day3/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                if line != ""
                {
                    map.push(line.chars().collect::<Vec<char>>());
                }
            }
        }
    }

    let mut amount_squares: u32 = 0;

    for y in 0..map.len()
    {
        for x in 0..map[y].len()
        {
            if map[y][x] == '#'
            {
                // If we are at the end, continue.
                if x + 1 == map[y].len()
                {
                    continue;
                }

                let mut right: Option<usize> = find_right(&map, x + 1, y);

                while right.is_some()
                {
                    // Calculate length.
                    let length: usize = right.unwrap() - x;

                    // Check if square exists.
                    if find_square(&map, x, y, length)
                    {
                        amount_squares += 1;
                    }

                    right = find_right(&map, right.unwrap() + 1, y);
                }
            }
        }
    }

    println!("Part 1: {}", amount_squares);
}

pub fn part2()
{
    let mut map: Vec<Vec<char>> = Vec::new();

    if let Ok(lines) = utils::read_lines("src/day3/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                if line != ""
                {
                    map.push(line.chars().collect::<Vec<char>>());
                }
            }
        }
    }

    solve_part2(map);
}

fn solve_part2(map: Vec<Vec<char>>) -> u32
{
    // Collect the position of every tree.
    let mut points: Vec<(i64, i64)> = Vec::new();

    for y in 0..map.len()
    {
        for x in 0..map[y].len()
        {
            if map[y][x] == '#'
            {
                points.push((x as i64, y as i64));
            }
        }
    }

    // Sort the points so every pair has one fixed order.
    points.sort();

    let point_set: HashSet<(i64, i64)> = points.iter().copied().collect();

    let mut amount_edges: u32 = 0;

    for i in 0..points.len()
    {
        for j in i + 1..points.len()
        {
            let p1 = points[i];
            let p2 = points[j];

            let dx = p2.0 - p1.0;
            let dy = p2.1 - p1.1;

            println!("dx = {}", dx);
            println!("dy = {}", dy);

            // Rotate the edge 90 degrees.
            let rx = -dy;
            let ry = dx;


            if point_set.contains(&(p1.0 + rx, p1.1 + ry)) &&
                point_set.contains(&(p2.0 + rx, p2.1 + ry))
            {
                amount_edges += 1;
            }
        }
    }

    let amount_squares: u32 = amount_edges / 2;

    println!("Part 2: {}", amount_squares);

    return amount_squares;
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn example1()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#']
        ];

        assert_eq!(solve_part2(map), 1);
    }

    #[test]
    fn example2()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['.', '#', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '#', '.']
        ];

        assert_eq!(solve_part2(map), 1);
    }

    #[test]
    fn example3()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '.']
        ];

        assert_eq!(solve_part2(map), 1);
    }

    #[test]
    fn example4()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['.', '.', '.', '.', '#', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '#', '.', '.', '.', '.']
        ];

        assert_eq!(solve_part2(map), 1);
    }

    #[test]
    fn example5()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['#', '.', '.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '#', '.', '.', '#'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '.', '.', '.'],
            vec!['#', '.', '.', '#', '.', '.', '#']
        ];

        assert_eq!(solve_part2(map), 6);
    }

    #[test]
    fn example6()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['.', '.', '#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#', '.', '.'],
            vec!['.', '#', '.', '.', '.', '.', '#'],
            vec!['.', '.', '.', '#', '.', '.', '.'],
            vec!['#', '.', '.', '.', '.', '#', '.'],
            vec!['.', '.', '#', '.', '.', '.', '.'],
            vec!['.', '.', '.', '.', '#', '.', '.']
        ];

        assert_eq!(solve_part2(map), 6);
    }

    #[test]
    fn example7()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['#', '.', '#', '#', '#'],
            vec!['.', '#', '#', '.', '#'],
            vec!['#', '#', '.', '#', '#'],
            vec!['.', '#', '.', '#', '.'],
            vec!['.', '#', '#', '.', '#']
        ];

        assert_eq!(solve_part2(map), 5);
    }

    #[test]
    fn example8()
    {
        let map: Vec<Vec<char>> = vec![
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#'],
            vec!['#', '#', '#', '#', '#', '#', '#']
        ];

        assert_eq!(solve_part2(map), 196);
    }
}
