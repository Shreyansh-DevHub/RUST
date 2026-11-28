use rand::RngExt;
use std::io;
use std::cmp::Ordering;



fn main() 
{
    println!("guess the number");

    let secret_number: u32 = rand::rng().random_range(1..=100);
    println!("the secret number is: {secret_number}");

    loop {
        println!("input your guess");
        let mut guess: String = String::new();
        io::stdin().read_line(&mut guess).expect("failed to readline.");


        let guess: u32 = guess.trim().parse().expect("please type a valid number");
        println!("you guessed: {guess}");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("too small"),
            Ordering::Greater => println!("too large"),
            Ordering::Equal => {
                println!("you guessed correct");
                break;
            }

        }

    }
}
