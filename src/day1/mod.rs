use crate::utils;

pub fn part1()
{
    let mut ids: Vec<usize> = vec!(0; 1000 as usize);
    let mut mul: usize = 1;

    if let Ok(lines) = utils::read_lines("src/day1/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                ids[line.parse::<usize>().unwrap()] += 1;
            }
        }
    }

    for _ in 0..3
    {
        let mut max_value: usize = 0;
        let mut max_pos: usize = 0;

        for (pos, value) in ids.iter().enumerate()
        {
            if *value > max_value
            {
                max_value = *value;
                max_pos = pos;
            }
        }

        ids[max_pos] = 0;
        mul = mul * max_pos;
    }

    println!("Part 1: {}", mul);
}
