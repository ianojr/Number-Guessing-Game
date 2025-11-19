
use std::io;

fn main() {
    let number = rand::random_range(1..100);
    println!("{}", number);

    println!("Welcome to the number guessing game!");
    println!("Enter the number of Trials you want to try.");

    let mut trials = String::new();
    let mut counter = 0;

    io::stdin().read_line(&mut trials).expect("Failed to read the trials input");

    let no_of_trials = trials.trim().parse().unwrap();

    while counter < no_of_trials {
        let guessed_number = rand::random_range(1..=100);

        println!("Guess a number btn 0 - 100: ");

        let mut user_number = String::new();
        io::stdin().read_line(&mut user_number).expect("Failed to get user guessed number!");
        let user_num: i32 = user_number.trim().parse().unwrap();

        if user_num >= 0 || user_num <= 100 {
            // compute and check the distance btn the user entered number and the random generated
            if guessed_number == user_num {
                println!("You Won! {}", guessed_number);
            } else {
                println!("You lost! {}", guessed_number);
            }
        } else {
            println!("Ensure to enter a number btn 0 - 100");
        }
        counter += 1;
    }
    println!("The number of trials ended!!!!");
    
}
