use std::io::Write;

fn prompt<T: std::str::FromStr>(message: &str) -> T {
    let mut input = String::new();
    loop {
        print!("{message}");
        let _ = std::io::stdout().flush();
        std::io::stdin()
            .read_line(&mut input)
            .expect("error: unable to read user input");
        match input.trim().parse::<T>() {
            Ok(value) => {
                return value;
            }
            Err(_) => {
                println!("Invalid input. Please try again.");
            }
        }
    }
}

fn nextCollatzNumber(n: i64) -> i64 {
    if n <= 1 {
        println!("n must be greater than 1");
        return -1;
    }

    if n & 1 == 1 {
        return n * 3 + 1;
    } else {
        return n / 2;
    }
}

fn main() {
    let mut n = prompt::<i64>("n = ");

    if (n <= 1) {
        println!("n must be greater than 1");
        return;
    }

    while (n != 1) {
        n = nextCollatzNumber(n);
        if (n == -1) {
            return;
        }
        println!("{n}");
    }
}
