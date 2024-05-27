use std::io;

fn main() {
    let secret_answer = "The letter e";
    let mut count_trial = 1;

    loop {
        let mut answer = String::new();
        println!(" I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");

        io::stdin()
            .read_line(&mut answer)
            .expect("Failed to read line");

        if answer.trim() != secret_answer {
            count_trial += 1;
        } else {
            println!("Number of trials: {count_trial}");
            break;
        }
    }
}

