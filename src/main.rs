/*
By: <Seren Greig>
Date: 2026-04-07
Program Details: <Challenge program 2, a program to determine the score and winner of a basketball game of the Apples VS the Bananas.>
*/
use std::io;
fn main() {
    let mut inputa3 = String::new();
    io::stdin().read_line(&mut inputa3).expect("");
    let numa3: i32 = inputa3.trim().parse().expect("");
    let mut inputa2 = String::new();
    io::stdin().read_line(&mut inputa2).expect("");
    let numa2: i32 = inputa2.trim().parse().expect("");
    let mut inputa1 = String::new();
    io::stdin().read_line(&mut inputa1).expect("");
    let numa1: i32 = inputa1.trim().parse().expect("");
   
    let mut inputb3 = String::new();
    io::stdin().read_line(&mut inputb3).expect("");
    let numb3: i32 = inputb3.trim().parse().expect("");
    let mut inputb2 = String::new();
    io::stdin().read_line(&mut inputb2).expect("");
    let numb2: i32 = inputb2.trim().parse().expect("");
    let mut inputb1 = String::new();
    io::stdin().read_line(&mut inputb1).expect("");
    let numb1: i32 = inputb1.trim().parse().expect("");

    let a: i32 = numa3 * 3 + numa2 * 2 + numa1;
    let b: i32 = numb3 * 3 + numb2 * 2 + numb1;

    if a > b {
         println!("A");
    } else if a < b {
        println!("B");
    } else if a == b {
        println!("T");
    }
}
