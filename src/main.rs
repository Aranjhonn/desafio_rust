
fn retorno_da_funcao() -> i8 {
    // return 1; // opção 1
    1 // opção 2
}

fn escrever_algo() { // função sem retorno
    println!("Oiiiiii")
}

fn funcao_com_parametro(valor: String,  numero: i32) -> String {
    format!("{} - {}", valor, numero)
}


fn main() {
    let x: i8 = retorno_da_funcao();
    escrever_algo();
    escrever_algo();
    escrever_algo();

    println!("{}", x);

    let valor_concatenado = funcao_com_parametro("Aranjhonn".to_string(), 40);
    println!("{}", valor_concatenado);
}