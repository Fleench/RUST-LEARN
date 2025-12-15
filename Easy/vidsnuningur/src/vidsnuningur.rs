/****************************
* Problem Name: vidsnuningur
 * Problem URL:  https://open.kattis.com/problems/vidsnuningur
 * Author:       Glenn Sutherland
 * Date:         2025-12-15
 */
use std::io::{self, BufRead};
fn main() {
    // Lock the standard input for efficiency (avoids relocking on every iteration)
    let stdin = io::stdin();
    let locked_stdin = stdin.lock();
    let mut lines = locked_stdin.lines();
    let mut chars:Vec<char> = lines.next().unwrap().unwrap().chars().collect();
    chars.reverse();
    println!("{}",chars.iter().collect::<String>());
}
