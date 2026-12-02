use std::collections::HashMap;

use crate::utils;

pub fn part1()
{
    let lookup: HashMap<char, HashMap<char, u32>> = HashMap::from([
        ('r', HashMap::from([('r', 6), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)])),
        ('o', HashMap::from([('o', 6), ('y', 1), ('g', 2), ('b', 3), ('v', 4), ('r', 5)])),
        ('y', HashMap::from([('y', 6), ('g', 1), ('b', 2), ('v', 3), ('r', 4), ('o', 5)])),
        ('g', HashMap::from([('g', 6), ('b', 1), ('v', 2), ('r', 3), ('o', 4), ('y', 5)])),
        ('b', HashMap::from([('b', 6), ('v', 1), ('r', 2), ('o', 3), ('y', 4), ('g', 5)])),
        ('v', HashMap::from([('v', 6), ('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5)])),
    ]);

    if let Ok(line) = utils::read_all("src/day2/input")
    {
        let mut program: Vec<char> = line.chars().rev().collect();

        let mut distance: u32 = 0;

        let mut from: char = 'r';
        let mut to: char = program.pop().unwrap();

        // Works as last char is an \n and we skip it.
        while !program.is_empty()
        {
            distance += lookup[&from][&to];

            from = to;
            to = program.pop().unwrap();
        }

        println!("Part 1: {}", distance);
    }
}

pub fn part2()
{

}
