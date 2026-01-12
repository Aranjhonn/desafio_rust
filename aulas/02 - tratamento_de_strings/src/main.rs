// use std::io;

// fn main() {
//     let s: String = "oláa".to_string();
//     let s: String = String::from("Olá");

//     let s: String = String::new();
//     let s: String = "".to_string();

//     let mut z: String = String::new();
//     z += "teste ";

//     println!("{}", s);
    
// }

//use std::io;

// fn main() {
//     let s: &str = "   Hello, world!   ".trim();
//     // let s: &str = "   Hello, world!   ".trim_end();
//     // let s: &str = "   Hello, world!   ".trim_start();

//     println!("-{}-", s);   
    
// }

// fn main() {
//     // let s: String = "hello".to_uppercase();
//     let s: String = "HELLO".to_lowercase();
//     println!("{}", s);
// }

// fn main() {
//     let original: &str = "Hello, world! ";
//     let replaced: String = original.replace("world", "Rust");
//     println!("{}", replaced); // Saída: Hello, Rust!
// }

// use inflector::Inflector;

// fn main() {
//     let s: String = "hello_world".to_camel_case();
//     println!("{}", s);

//     let s: String = "helloWorld".to_snake_case();
//     println!("{}", s);

//     let s: String = "helloWorld".to_pascal_case();
//     println!("{}", s);
// }


// fn main() {
//     // Inverter caracteres de uma string
//     let s: String = "hello".chars().rev().collect();
//     println!("{}", s); // Saída: olleh
// }


// fn main() {
//     // Contar uma quantidade de bits
//     // let quantidade: usize = "héllo".len();
//     // Contar uma quantidade de chars
//     let quantidade: usize = "héllo".chars().count();
//     println!("Quantidade de: {}", quantidade); // Saída: 5
// }

// fn main() {
//     let contains_substring: bool = "Hello, world!".contains("world");
//     println!("existe?: {}", contains_substring); // Saída: true

//     let contains_substring: bool = String::from("Hello, world!").contains("world");
//     println!("existe?: {}", contains_substring); // Saída: true


// }


// fn main() {
//     let texto: &str = "Hello, world! Welcome to Rust programming.";

//     // Dividindo a String pelo espaço
//     let palavras: Vec<&str> = texto.split(' ').collect();

//     println!("{:?}", palavras);
// }


// fn main() {
//     // Substring
//     let s: &str = "hello";
//     let substring: &str = &s[0..2];

//     println!("{}", substring); // Saída: he
// }


// use regex::Regex;

// fn main() {
//     let email_regex: Regex = Regex::new(r"^\w+@\w+\.\w+$").unwrap();
//     let email: &str = "examplo@exemplo.com";

//     if email_regex.is_match(email) {
//         println!("O email '{}' é válido.", email);
//     } else {
//         println!("O email '{}' é inválido.", email);
//     }
// }


// use regex::Regex;

// fn main() {
//     let phone_regex: Regex = Regex::new(r"\(?\b\d{2}\)?\s?\d{4,5}-?\d{4}\b").unwrap();
//     let text: &str = "O meu telefone é (12) 93333-6266. d sd ds ds ds ds dssd";

//     match phone_regex.captures(text) {
//         Some(caps) => println!("Número encontrado: {}", caps.get(0).unwrap().as_str()),
//         None => println!("Não foi encontrado nenhum número de telefone."),

//     }
// }
