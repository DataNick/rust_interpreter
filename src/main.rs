use std::env;
use std::fs;
use std::io::{self, Write};

fn main() {
    let args: Vec<String> = env::args().collect();
    
    if args.len() > 2 {
        println!("Usage: crafty_interpreter [script]");
        std::process::exit(64);
    } else if args.len() == 2 {
        run_file(&args[1]);
    } else {
      println!("The answer is {}", args[0]);
      run_prompt();
    }
}

fn run_file(path: &str) {
    let contents = fs::read_to_string(path).expect("Error reading file");
    run(&contents);
}

fn run_prompt() {
    let mut input = String::new();
    loop {
        print!(">>> ");
        io::stdout().flush().unwrap();
        
        if io::stdin().read_line(&mut input).unwrap() == 0 {
            break;
        }
        
        run(&input);
        input.clear();
    }
}

fn run(source: &str) {
    // TODO: Implement the actual interpreter logic here
    println!("Running: {}", source);
}
