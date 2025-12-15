/****************************
* Problem Name: takkfyrirmig
 * Problem URL:  https://open.kattis.com/problems/takkfyrirmig
 * Author:       Glenn Sutherland
 * Date:         2025-12-14
 */
use std::io::{self, BufRead};

fn main() {
    // Lock the standard input for efficiency (avoids relocking on every iteration)
    let stdin = io::stdin();
    let locked_stdin = stdin.lock();
    
    // Iterate over every line of input
    for line_result in locked_stdin.lines() {
        // Handle the Result, taking the String out of the Ok variant
        let line = line_result.expect("Failed to read line"); 
        
        // At this point, `line` is a String containing one line of input (without the newline character if you use .lines() on the lock)
        if !line.trim().parse::<i64>().is_ok() {
    // This block executes if the line contains a valid integer
    println!("Takk {}",line);
    	}
}
}
