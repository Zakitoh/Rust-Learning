use std::io;

fn main() {
    let nome_mulher = "grazielly";
    let nome_homem = "isaque";
    
    let mut entrada = String::new();
    println!("Quem e a mulher do casal?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha.");

    if entrada.trim().to_lowercase() != nome_mulher {
        println!("Nome incorreto!");
        return;
    } else {
        println!("Nome correto! {nome_mulher}");
    }
    entrada.clear();

    println!("Quem e o homem do casal?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha.");

    if entrada.trim().to_lowercase() != nome_homem {
        println!("Nome incorreto!");
        return;
    } else {
        println!("Nome correto! {nome_homem}");
        println!("The best casal of the planeta terra, Zaza e Lily S2");
    }

}