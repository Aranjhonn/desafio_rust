use std::io;
use chrono::{Utc, Datelike};
use regex::Regex;

fn main() {
    /*
        Dado que eu tenha um ano de nascimento, e faço a subtração pelo ano atual,
        então devo ter o valor da idade da pessoa.
    */

    println!("Digite a data de seu nascimento (dd/mm/aaaa):");

    let mut data_nascimento = String::new();

    io::stdin()
        .read_line(&mut data_nascimento)
        .expect("Falha ao ler a data de nascimento");

    let data_regex = Regex::new(r"^\d{2}/\d{2}/\d{4}$").unwrap();

    if !data_regex.is_match(&data_nascimento.trim()) {
        panic!("Formato de data inválido. Use dd/mm/aaaa.");
    } 

    let data_split: Vec<&str> = data_nascimento.split('/').collect();

    let dia_usuario: i32 = data_split[0]
        .trim()
        .parse()
        .expect("Falha ao converter o dia de nascimento");

    let mes_usuario: i32 = data_split[1]
        .trim()
        .parse()
        .expect("Falha ao converter o mês de nascimento");

    let ano_usuario: i32 = data_split[2]
        .trim()
        .parse()
        .expect("Falha ao converter o ano de nascimento");

    let data_atual = Utc::now();
    let dia_atual: u32 = data_atual.day();
    let mes_atual: u32 = data_atual.month();
    let ano_atual: u32 = data_atual.year() as u32;

    let mut idade_usuario: u8 = (ano_atual - ano_usuario as u32) as u8;  

    if mes_atual < mes_usuario as u32 || (mes_atual == mes_usuario as u32 && dia_atual < dia_usuario as u32) {
        idade_usuario -= 1;
    }

    println!("Você tem {} anos.", idade_usuario);
    println!("Continuar...");
}