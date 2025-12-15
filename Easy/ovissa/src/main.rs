/****************************
* Problem Name: ovissa
 * Problem URL:  https://open.kattis.com/problems/ovissa
 * Author:       Glenn Sutherland
 * Date:         2025-12-15
 */
use std::io::{self, BufRead};
fn main() {
    // Lock the standard input for efficiency (avoids relocking on every iteration)
    let stdin = io::stdin();
    let locked_stdin = stdin.lock();
    for line_result in locked_stdin.lines() {
        // Handle the Result, taking the String out of the Ok variant
        let line = line_result.expect("Failed to read line"); 
        println!("{}",line.len());
    }
}
