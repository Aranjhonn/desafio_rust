use std::io;

fn main() {
    let s: String = "oláa".to_string();
    let s: String = String::from("Olá");

    let s: String = String::new();
    let s: String = "".to_string();

    let mut z: String = String::new();
    z += "teste ";

    println!("{}", s);
}


