use std::io;

fn main() {
    let mut entrada = String::new();
    println!("Digite o numero para somar com ele mesmo.");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();

    let mut num: i32 = entrada.trim().parse().unwrap();

    entrada.clear();

    println!("Digite o valor maximo ao qual ele ao ser igual ou ultrapassar o programa encerre.");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();

    let max: i32 = entrada.trim().parse().unwrap();

    let resultado = loop {
        println!("{num}");
        num += num;
        if num > max {
            println!("Ultrapassou {max}!");
            break num; 
        }
    };
    println!("Resultado que ultrapassou: {resultado}");
    println!("Programa encerrado!")
}