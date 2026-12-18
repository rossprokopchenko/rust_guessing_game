use std::cmp::Ordering;
use rand::Rng;


fn main() {
    random_game(1)
}

fn random_game(game_iterations: i8) {

    println!("Try to guess the random number:");

    let random_number = rand::thread_rng().gen_range(0..=100);
    let mut guess_iterations = 1;

    loop {
        let mut guess = String::new();
        // get guess from user
        std::io::stdin().read_line(&mut guess).expect("Failed to read line");

        // try to parse the guess
        let guess: u8 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Received invalid input.");
                continue
            }
        };

        // output random number and guess conclusion

        match guess.cmp(&random_number) {
            Ordering::Less => println!("Your guess is less than the random number."),
            Ordering::Equal =>  {
                println!("You guessed it! It took you {guess_iterations} guesses to guess the number. You also played the game {game_iterations} times.");
                
                random_game(game_iterations + 1)
            },
            Ordering::Greater => println!("Your guess is greater than the random number."),
        }
        
        guess_iterations += 1;
    }

}