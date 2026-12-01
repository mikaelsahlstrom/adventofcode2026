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

pub fn part2()
{
    let mut ids: Vec<usize> = vec!(usize::MAX; 1000 as usize);
    let mut mul: usize = 1;

    if let Ok(lines) = utils::read_lines("src/day1/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                let id = line.parse::<usize>().unwrap();
                if ids[id] == usize::MAX
                {
                    ids[id] = 0;
                }

                ids[line.parse::<usize>().unwrap()] += 1;
            }
        }
    }

    for _ in 0..3
    {
        let mut min_value: usize = usize::MAX;
        let mut min_pos: usize = 0;

        for (pos, value) in ids.iter().enumerate()
        {
            if *value < min_value
            {
                min_value = *value;
                min_pos = pos;
            }
        }

        ids[min_pos] = usize::MAX;
        mul = mul * min_pos;
    }

    println!("Part 2: {}", mul);
}
