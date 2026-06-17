use rand::Rng;
use std::io;

use std::cmp::Ordering;

fn main() {
    println!("Introduce the number:");
    let mut number = String::new();

    io::stdin().read_line(&mut number).expect("Failed");

    let secret_number = rand::thread_rng().gen_range(0..=100);

    let number: u32 = number.trim().parse().expect("Please write a number!");

    match number.cmp(&secret_number) {
        Ordering::Less => println!("Too small!"),
        Ordering::Greater => println!("Too big!"),
        Ordering::Equal => println!("Win!"),
    }
}
