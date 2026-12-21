use std::io;
fn main() {
    let mut entrada = String::new();
    println!("Quantas vezes devo falar eu te amo?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");
    let vezes: i32 = entrada.trim().parse().unwrap(); // unwrap faz a mesma coisa que o expect porem ele nao apresenta a mensagem de erro personalizada minha e sim a do proprio rust
    
    let mut contador: i32 = 0;
    while contador != vezes {
        contador += 1;
        if contador % 2 == 0 {
            println!("EU TE AMO MUITOOOOO LILY");
        } else {
            println!("Eu te amo minha princesa hihi");
        }
    }
}