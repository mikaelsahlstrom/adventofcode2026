use crate::utils;

enum Op
{
    Add(i64),     // acc = acc + X
    SubFrom(i64), // acc = X - acc
}

enum Condition
{
    None,
    Less(i64),    // if acc < Y
    Greater(i64), // if acc > Y
}

struct Instruction
{
    op: Op,
    condition: Condition,
}

fn parse_instruction(line: &str) -> Instruction
{
    let (instruction, condition) = line.split_once(" if ").unwrap_or((line, ""));

    let condition = if condition.is_empty()
    {
        Condition::None
    }
    else
    {
        let mut parts = condition.split_whitespace();
        parts.next().unwrap(); // "acc"
        let comparator = parts.next().unwrap();
        let value: i64 = parts.next().unwrap().parse().unwrap();

        match comparator
        {
            "<" => Condition::Less(value),
            ">" => Condition::Greater(value),
            _ => panic!("unknown condition: {}", line)
        }
    };

    let op = if let Some(rest) = instruction.strip_prefix("acc = acc + ")
    {
        Op::Add(rest.parse().unwrap())
    }
    else if let Some(rest) = instruction.strip_prefix("acc = ").and_then(|rest| rest.strip_suffix(" - acc"))
    {
        Op::SubFrom(rest.parse().unwrap())
    }
    else
    {
        panic!("unknown instruction: {}", line);
    };

    Instruction { op, condition }
}

fn parse_program() -> Vec<Instruction>
{
    let mut program: Vec<Instruction> = Vec::new();

    if let Ok(lines) = utils::read_lines("src/day11/input")
    {
        for line in lines
        {
            if let Ok(line) = line
            {
                if line.is_empty()
                {
                    continue;
                }

                program.push(parse_instruction(&line));
            }
        }
    }

    program
}

fn run(program: &[Instruction], mut acc: i64) -> i64
{
    for instruction in program
    {
        let condition_met = match &instruction.condition
        {
            Condition::None => true,
            Condition::Less(threshold) => acc < *threshold,
            Condition::Greater(threshold) => acc > *threshold,
        };

        if !condition_met
        {
            continue;
        }

        match instruction.op
        {
            Op::Add(value) => acc += value,
            Op::SubFrom(value) => acc = value - acc,
        }
    }

    acc
}

pub fn part1()
{
    let program = parse_program();
    let location = run(&program, 2026);
    println!("Part 1: {}", location);
}

pub fn part2()
{

}
