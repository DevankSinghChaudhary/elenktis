use std::io;

pub fn user_input() -> String {
    println!("Elenktis v1.0");
    let mut input: String = String::new();

    println!("What to open:");
    io::stdin()
        .read_line(&mut input)
        .expect("Enter Right Input!");

    input.trim().to_string()
}
