use crate::utils;

fn works(line: &str, k: usize) -> bool
{
    let mut seen: Vec<Option<char>> = vec![None; k];
    let line_chars: Vec<char> = line.chars().collect();

    for i in 0..line_chars.len()
    {
        if line_chars[i] == '?'
        {
            continue;
        }

        let r = i % k;

        if seen[r].is_some() && seen[r] != Some(line_chars[i])
        {
            return false;
        }

        if seen[r].is_none()
        {
            seen[r] = Some(line_chars[i]);
        }
    }

    return true;
}

fn min_instructions(line: &str) -> usize
{
    let length = line.chars().count();

    for k in 1..=length
    {
        if works(line, k)
        {
            return k;
        }
    }

    return length;
}

pub fn part1()
{
    let mut instructions = 0;

    if let Ok(lines) = utils::read_lines("src/day4/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                instructions += min_instructions(line.as_str());
            }
        }
    }

    println!("Part 1: {}", instructions);
}

pub fn part2()
{
    let mut barcode = String::new();

    if let Ok(lines) = utils::read_lines("src/day4/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                barcode.push_str(line.trim());
            }
        }
    }

    println!("Part 2: {}", min_instructions(barcode.as_str()));
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn example_barcodes()
    {
        assert_eq!(min_instructions("rgbrgbrgbr"), 3);
        assert_eq!(min_instructions("?rv"), 2);
        assert_eq!(min_instructions("o??v???y"), 5);
        assert_eq!(min_instructions("??bg?v??"), 4);
        assert_eq!(min_instructions("??b?????"), 1);
        assert_eq!(min_instructions("???"), 1);
    }

    #[test]
    fn example_total()
    {
        let example = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        let total: usize = example.lines().map(min_instructions).sum();

        assert_eq!(total, 16);
    }

    #[test]
    fn example_giant_barcode()
    {
        // Part 2: the same lines glued together form one long barcode.
        let lines = [
            "rro??",
            "?g",
            "?g???",
            "??r?????",
            "??g?",
            "??",
            "yy?v?o",
            "???v",
            "b?g??",
            "?y??v?or",
            "????r?o",
            "??",
            "?????",
            "?r??v?r",
        ];

        let barcode: String = lines.concat();

        assert_eq!(barcode.chars().count(), 70);
        assert_eq!(min_instructions(&barcode), 16);
    }
}
