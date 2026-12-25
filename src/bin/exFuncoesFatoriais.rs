// Tipos de funcoes fatoriais

/*

Limite máximo por tipo inteiro


Tipo	Maior n válido	    Valor de n!
u8	        5	            120
u16	        8	            40_320
u32	        12	            479_001_600
u64	        20	            2_432_902_008_176_640_000
u128	    34	            295_232_799_039_604_140_847_618_609_643_520_000_000

*/

// Solucao com for
fn fatorial_classico(n: i64) -> i64 {
    let mut fatorial: i64 = 1;
    for i in 2..=n {
        fatorial *= i
     }
    fatorial
}

// Solucao recursiva, gasta muita memoria
fn fatorial_recursivo(n: i64) -> i64 {
    if n<=1 {
        return 1;
    }

    n * fatorial_recursivo(n-1)
}

// Solucao usando iterador
fn fatorial_iterador(n: i64) -> i64 {
    return (1..=n).product();
}


fn main () {
    let x: i64 = 20;
    println!("Fatorial classico {}", fatorial_classico(x));
    println!("Fatorial recursivo {}", fatorial_recursivo(x));
    println!("Fatorial iterador {}", fatorial_iterador(x));
}