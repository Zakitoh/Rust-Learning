use std::io;

fn main() {
    let mut entrada = String::new();
    let mut contador: i32 = 0;
    println!("Qual o valor maximo que deseja chegar?");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();
    let mut max: i32 = entrada.trim().parse().unwrap();

    entrada.clear();

    println!("De quanto em quanto se deve somar? (Ele diminuira tambem o valor max)");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();
    let mut soma: i32 = entrada.trim().parse().unwrap();
    
    'meu_externo: loop{
        contador += 1;
        println!("{contador} soma = {soma}");
        loop {
            max -= soma;
            soma += soma;
            if soma >= max {
                println!("Soma atingiu o valor max. Soma = {soma} Max = {max}");
                break 'meu_externo; // quebra o ciclo todo do loop
            } else { break; } // quebra apenas o loop interno
        }
        println!("Valor atual max: {max}");
    }
}