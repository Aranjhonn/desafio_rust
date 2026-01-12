
// fn main() {
//     let x: i8 = 5;
//     let y: i8 = x; // Estou fazendo uma cópia de 'x' para 'y' (tipos primitivos = armazenam na memória stack)

//     println!("x: {}, y: {}", x, y);
// }


// fn main() {
//     let x: String = String::from("Alunos de Rust");
//     // let y: String = x.clone(); // Estou movendo 'x' para 'y' (tipos complexos = armazenam na memória heap). Não tem tanta perfórmance, pois duplica dados na memória 'Heap', mas permite usar os dois valores.

//     let y: &String = &x; // Aponta para o mesmo local na memória (Heap), sem duplicar dados. Permite usar os dois valores. (Aponta para o ponteiro na memória stack)

//     println!("x: {}, y: {}", x, y);
// }