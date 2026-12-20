const HORAS_EM_SEGUNDOS: i32 = 1 * 60 * 60;
const MINUTOS_EM_SEGUNDOS: i32 = 1 * 60;
const _DIAS_EM_SEGUNDOS: i32 = 24 * 60 * 60; // o _ retira o warning do rust fazendo ele entender que a variavel ou const sem utilizar e intencional
use std::io;

fn main() {
    let mut entrada = String::new();

    println!("Quantas horas passou fora?");
    io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha.");
        let horas: i32 = entrada.trim().parse().expect("Digite numeros, e que sejam sem virgulas!");
    
    entrada.clear();

    println!("Quantos minutos passou fora?");
        io::stdin()
        .read_line(&mut entrada)
        .expect("Falha ao ler a linha");
        let minutos: i32 = entrada.trim().parse().expect("Digite numeros, e que sejam sem virgulas!");

    println!("Tempo passado fora {}h{}m", horas , minutos);
    println!("Tempo em segundos: {}", (horas * HORAS_EM_SEGUNDOS) + (minutos * MINUTOS_EM_SEGUNDOS)); 
    // () servem para definir a ordem de prioridade das operações (precedência) e organizar visualmente o cálculo.
}