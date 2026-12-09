use std::collections::HashSet;

// The fancy microwave's screen can only display at most four digits.
const MAX_DISPLAY: u32 = 10000;

#[derive(PartialEq, Debug)]
enum Button
{
    None,
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace((u32, u32)),
    Octal,
    Bksp,
}

impl Button
{
    pub fn execute(&self, from: u32) -> u32
    {
        match self
        {
            Button::None => from,
            Button::Append(i) =>
            {
                let result: String = from.to_string() + i.to_string().as_str();
                result.parse::<u32>().unwrap()
            },
            Button::Multiply(i) => from * i,
            Button::Divide(i) => from / i,
            Button::Replace((a, b)) =>
            {
                let result = from.to_string().replace(&a.to_string(), &b.to_string());
                result.parse::<u32>().unwrap()
            },
            Button::Octal =>
            {
                format!("{:o}", from).parse::<u32>().unwrap()
            },
            Button::Bksp =>
            {
                let mut result = from.to_string();
                result.pop().unwrap();
                if result != ""
                {
                    result.parse::<u32>().unwrap()
                }
                else
                {
                    0
                }
            }
        }
    }

    pub fn execute_capped(&self, from: u32) -> Option<u32>
    {
        let result = match self
        {
            Button::None => Some(from),
            Button::Append(i) =>
            {
                let result: String = from.to_string() + i.to_string().as_str();
                result.parse::<u32>().ok()
            },
            Button::Multiply(i) => from.checked_mul(*i),
            Button::Divide(i) => Some(from / i),
            Button::Replace((a, b)) =>
            {
                let result = from.to_string().replace(&a.to_string(), &b.to_string());
                result.parse::<u32>().ok()
            },
            Button::Octal =>
            {
                format!("{:o}", from).parse::<u32>().ok()
            },
            Button::Bksp =>
            {
                let mut result = from.to_string();
                result.pop();
                if result != ""
                {
                    result.parse::<u32>().ok()
                }
                else
                {
                    Some(0)
                }
            }
        };

        match result
        {
            Some(value) if value < MAX_DISPLAY => Some(value),
            _ => None
        }
    }
}

pub fn part1()
{
    // [7] [*5] [1->9] [/3] [oct] [0->5] [9] [*9] [bksp]
    let input: Vec<Button> = vec![
        Button::Append(7),
        Button::Multiply(5),
        Button::Replace((1, 9)),
        Button::Divide(3),
        Button::Octal,
        Button::Replace((0, 5)),
        Button::Append(9),
        Button::Multiply(9),
        Button::Bksp
    ];

    let mut found: Vec<u32> = vec![0];

    for button1 in &input
    {
        let mut current: u32 = 0;

        if matches!(button1, Button::None)
        {
            continue;
        }

        for button2 in &input
        {
            if matches!(button2, Button::None)
            {
                current = button1.execute(current);

                if !found.contains(&current)
                {
                    found.push(current);
                }

                current = 0;
                continue;
            }

            for button3 in &input
            {
                if matches!(button3, Button::None)
                {
                    current = button1.execute(current);
                    current = button2.execute(current);

                    if !found.contains(&current)
                    {
                        found.push(current);
                    }

                    current = 0;
                    continue;
                }

                current = button1.execute(current);
                current = button2.execute(current);
                current = button3.execute(current);

                if !found.contains(&current)
                {
                    found.push(current);
                }

                current = 0;
            }
        }
    }

    let mut sum: u32 = 0;
    for i in found
    {
        sum += i;
    }

    println!("Part 1: {}", sum);
}

pub fn part2()
{
    // [7] [*5] [1->9] [/3] [oct] [0->5] [9] [*9] [bksp]
    let input: Vec<Button> = vec![
        Button::Append(7),
        Button::Multiply(5),
        Button::Replace((1, 9)),
        Button::Divide(3),
        Button::Octal,
        Button::Replace((0, 5)),
        Button::Append(9),
        Button::Multiply(9),
        Button::Bksp
    ];

    let mut found: HashSet<u32> = HashSet::new();
    found.insert(0);

    let mut queue: Vec<u32> = vec![0];

    while let Some(current) = queue.pop()
    {
        for button in &input
        {
            if let Some(result) = button.execute_capped(current)
            {
                if found.insert(result)
                {
                    queue.push(result);
                }
            }
        }
    }

    let mut sum: u32 = 0;
    for i in found
    {
        sum += i;
    }

    println!("Part 2: {}", sum);
}
