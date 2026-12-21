
fn main() {
    let dias_semana: [&str; 7] = ["Dom", "Seg", "Ter", "Qua", "Qui", "Sex", "Sab"];
    for (numero, dia) in dias_semana.iter().enumerate() { 
        let numero_dia = numero + 1;           
        println!("Dia {} {}", numero_dia, dia);
        if numero_dia == 7 {
            println!("Cupom liberado!");
        } else {
            println!("Nenhum Cupom");
        }
    }
    println!("{}", dias_semana[2]); // arrays utilizam [] para caso queira printar um item especifico do array
}
// iter transforma esse array em um fluxo para o laço for conseguir ler item por item. 
// enumerate se conecta logo depois do .iter(). Ele pega cada item que está vindo e coloca um contador automático junto com ele, formando um par (chamado de tupla em Rust).
// let numero dia so soma 1 pois o contador de rust comeca em 0, caso nao tenha o numero do dia estaria errado.