use std::io;

fn main() {
    let mut entrada = String::new();
    println!("Qual o primeiro numero que deseja multiplicar?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");
        let num1: f64 = entrada.trim().parse().expect("Digite numeros!");
    
    println!("Primeiro numero: {num1}");
    entrada.clear();

    println!("Qual o segundo numero para realizar a multiplicação?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");
        let num2: f64 = entrada.trim().parse().expect("Digite numeros!");

    let resultado: f64 = num1 * num2 * 8f64; // transformo o 8 no mesmo tipo da variavel para conseguir realizar o calculo
    // tambem poderia ser 8 as f64, ou se nao sem _ o _ serve apenas para enxergar e ser de mais facil entendimento

    println!("Resultado trunc: {}", resultado.trunc()); // Corta a parte decimal (direção ao zero)
    println!("Resultado floor: {}", resultado.floor()); // Arredonda sempre para baixo(direção a -∞)
    println!("Resultado ceil: {}", resultado.ceil()); // Arredonda sempre para cima (direção a +∞)
    println!("Resultado round para baixo: {}", resultado.round()); // Arredonda para o inteiro mais próximo (meio vai para longe do zero)  

} 