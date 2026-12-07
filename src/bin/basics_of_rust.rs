use std::num::ParseIntError;

struct Task {
    id: u32,
    title: String,
    done: bool,
}

fn main() {
    let mut first = Task{
        id: 1,
        title: "First task".to_string(),
        done: false,
    };

    first.done = true;

    println!("{} is done: {}!", first.title, first.done);

    let some_title: Option<String> = Some("Some Title".to_string());
    match some_title {
        Some(some_title) => println!("{}", some_title),
        None => println!("No Title"),
    }


    let parse: Result<u32, ParseIntError> = "42".parse::<u32>();
    match parse {
        Ok(n) => println!("{} is parsed: {}", first.title, n),
        Err(e) => println!("{} is failed: {}", first.title, e),
    }
}
