use std::io;

fn main() {
    let mut entrada = String::new();
    println!("Qual numero deseja dividir?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");

    let num1: f64 = entrada.trim().parse().expect("Digite numeros!");

    entrada.clear();

    println!("Qual numero voce deseja usar para dividir o numero escolhido e verificar se e divisivel?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");

    let numdivisao: f64 = entrada.trim().parse().expect("Digite numeros!");

    println!("{num1} Dividido por {numdivisao} resto = {}", num1 % numdivisao);

    let resultado = if num1 % numdivisao == 0 as f64 { 0 } else { 1 }; // transformo 0 em f64 pois uma divisao de f64 nao consegue entregar um inteiro
    if resultado == 0 {
        println!("O numero {num1} e divisivel por {numdivisao}");
    } else {
        println!("O numero {num1} nao e divisivel por {numdivisao}");
    }
}