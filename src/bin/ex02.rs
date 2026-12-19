// Blocos e Sombreamento

fn main() {
    println!("Inicio do programa");
    const X: i32 = 5;
    let y = 6;
    let mut z = 7;
    z = z + 1;
    
    println!("No inicio os valores sao: x={X}, y={y}, z={z}");

    {
        const X: i32 = 555;
        let y = 666;
        let mut z = 777;
        z = z + 1;
        println!("Dentro do bloco interno os valores sao: x={X}, y={y}, z={z}");

    }

    println!("Depois do bloco interno os valores sao: x={X}, y={y}, z={z}");
}