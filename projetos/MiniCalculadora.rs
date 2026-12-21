use std::io;

fn tabela() {
    println!("-===Mini Calculadora===-");
    println!("1 - Somar");
    println!("2 - Subtrair");
    println!("3 - Dividir");
    println!("4 - Multiplicar");
}

fn soma(x: f64, y:f64) -> f64 {
    return x+y;
}

fn subtrair(x: f64, y:f64) -> f64 {
    return x-y;
}

fn dividir(x: f64, y:f64) -> f64 {
    return x/y;
}

fn multiplicar(x: f64, y:f64) -> f64 { // o -> representa que a funcao ao ser executada da um valor daquele tipo de dado especificado, nesse caso -> f64, a funcao retorna um f64
    return x*y;
}

fn main() {
    let mut entrada = String::new();
    tabela();
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");
    let resposta: i32 = entrada.trim().parse().expect("Digite numeros, sem virgula!");
    if resposta > 4 || resposta < 0 { // || significa Or/Ou : && significa and/e
        println!("Opcao invalida.");
        return;
    }

    entrada.clear();

    println!("Digite o primeiro numero:");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");
    let num1: f64 = entrada.trim().parse().expect("Digite apenas numeros!");

    entrada.clear();

    println!("Digite o segundo numero:");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha.");
    let num2: f64 = entrada.trim().parse().expect("Digite apenas numeros!");

    let resultado: f64;

    resultado = if resposta == 1 { // resultado e imutavel porem como na sua criacao nao recebeu nenhum valor ele pode receber seu valor depois em outro momento
        soma(num1,num2)
    } else if resposta == 2 {
        subtrair(num1, num2)
    } else if resposta == 3 {
        dividir(num1, num2)
    } else if resposta == 4 {
        multiplicar(num1, num2)
    } else {
        println!("Opcao invalida");
        return;
    };

    println!("O resultado e: {}", resultado);
}