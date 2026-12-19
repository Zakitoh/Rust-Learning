fn main() {
    println!("Inicio do programa");
    let x = 5;
    println!("O valor de x e: {x}");
    let x = x + 1;
    println!("O valor de x e: {x}");

    {
        let x: i32 = x * 2;
        println!("O valor de x no bloco interno e: {x}");
    }
    println!("O valor de x depois do bloco interno e: {x}");

    let spaces = "   ";
    let spaces: usize = spaces.len();
    println!("O valor de spaces e: {spaces}");

    let mut spaces2 = "   ";
    println!("O valor de spaces2 e: {spaces2}");
    spaces2 = "qwerty";
    println!("O valor de spaces2 e: {spaces2}");
}