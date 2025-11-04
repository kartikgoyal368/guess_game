use rand::Rng;
use std::io;

use std::cmp::Ordering;

fn main() {
    let secret_number = rand::thread_rng().gen_range(1..=100);
     println!("Guess the number game!");

    loop { 
       
        println!("Please enter your guess:");

        let mut guess: String = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess_number: u32 =  match guess.trim().parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid input");
                continue;
            }
        };

        match guess_number.cmp(&secret_number) {
            Ordering::Greater => println!("Too high"),
            Ordering::Less => println!("Too Less"),
            Ordering::Equal => {
                println!("You Won");
                break;
            }
        }
    }
}
