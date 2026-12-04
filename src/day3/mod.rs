use crate::utils;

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

}
