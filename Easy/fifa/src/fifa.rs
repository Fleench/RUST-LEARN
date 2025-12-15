/****************************
* Problem Name: Fifa
 * Problem URL:  https://open.kattis.com/problems/fifa
 * Author:       Glenn Sutherland
 * Date:         2025-12-15
 */
use std::io::{self, BufRead};
fn main() {
    // Lock the standard input for efficiency (avoids relocking on every iteration)
    let stdin = io::stdin();
    let locked_stdin = stdin.lock();
    let mut lines = locked_stdin.lines();
    let imporvments = lines.next().unwrap().unwrap().trim().parse::<i64>().expect("Not a number");
    let changes_per_year = lines.next().unwrap().unwrap().trim().parse::<i64>().expect("Not a number");
    let start_year = 2022;
    let years_passed = imporvments / changes_per_year;
    let final_year = start_year + years_passed;
    println!("{}",final_year);
}
