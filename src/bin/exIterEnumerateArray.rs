fn main() {
    let ids: [i32; 10] = [13545, 123, 2314, 12, 543, 3213, 6543, 64366, 432, 412];
    println!("\n Utilizando range");
    for id in ids {
        println!("Id: {id}");
    }

    for (mut numero, id) in ids.iter().enumerate() { // mut no numero pois o contador do rust comeca em 0, o primeiro id nao
        numero += 1;
        println!("{numero} Id: {id}");
    }

    println!("\n Utilizando range reverso:");

    for id in ids.iter().rev() {
        println!("Id: {id}");
    }

    println!("\n Utilizando range dados especificos");

    for (mut numero, id) in ids.iter().enumerate() { // enumerate precisa do iter para iter criar um fluxo assim o enumerate conseguir contar cada elemento do fluxo
        numero += 1;
        if numero == 3 {
            println!("Id: {id}");
            println!("\n Programa encerrado");
            return;
        } else {
            println!("Id: {id}");
        }
    }
}