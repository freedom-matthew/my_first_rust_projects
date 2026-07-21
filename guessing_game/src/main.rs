use rand::random_range;
use std::cmp::Ordering;
use std::io::{self, Write};

const LOW: u8 = 1;
const HIGH: u8 = 100;

fn main() -> io::Result<()> {
    let secret: u8 = random_range(LOW..=HIGH);
    println!("Guess a number between {LOW} and {HIGH} (or type '0' to exit the program)!");

    let mut user_input = String::new();
    loop {
        print!("> ");
        io::stdout().flush()?;

        user_input.clear();
        io::stdin().read_line(&mut user_input)?;

        let Ok(n) = user_input.trim().parse::<i64>() else {
            println!("That's not a whole number.");
            continue;
        };

        if n == 0 {
            println!("The secret number was {secret}.");
            return Ok(());
        }

        let Ok(guess @ LOW..=HIGH) = u8::try_from(n) else {
            println!("{n} is outside {LOW} - {HIGH}.");
            continue;
        };

        match guess.cmp(&secret) {
            Ordering::Less => println!("Too small!"),
            Ordering::Greater => println!("Too big!"),
            Ordering::Equal => {
                println!("You win!");
                return Ok(());
            }
        }
    }
}
