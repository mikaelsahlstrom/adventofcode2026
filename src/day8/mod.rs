use crate::utils;

// Seed: abcde
// Password start: 60
// Password length: 8

pub fn part1()
{
    let seed: &str = "nctkdbwv";
    let password_start: usize = 1313;
    let password_length: usize = 16;

    let mut string: String = seed.to_string();
    let mut n: usize = 1;

    while string.len() < password_start + password_length
    {
        string.push_str(&string[n - 1..n - 1 + n].chars().rev().collect::<String>());
        n += 1;
    }

    let password: String = string[password_start - 1..password_start - 1 + password_length].to_string();
    println!("{}", password);
}


pub fn part2()
{

}
