use std::io;

fn main() {
    let mut x = String::new();
    println!("Digite uma mensagem:");
    io::stdin()
        .read_line(&mut x)
        .expect("Falha ao ler a linha");
    
    let mensagem = x.trim();
    println!("Sua mensagem: {mensagem}");
}