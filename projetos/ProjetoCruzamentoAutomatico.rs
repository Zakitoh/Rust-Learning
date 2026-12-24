/* 	Projeto do Cruzamento Automático - Primeira Versao

	Simula um carro sozinho em uma pista simples
*/

use std::thread::sleep;
use std::time::Duration;
use std::io;

/* Geometria do cruzamento

						largura V
				margem V|    |
						|    |
						|    |margem H
------------------------+----+--------
	ViaH  > > > 	   	|    |	    largura H
------------------------+----+--------
	perímetro H			|    |
						|    |
						|    |
						| ^  |perímetro V
						| ^  |
						| ^  |
						|ViaV|
						|    |


*/

const _VIAH_MARGEM: f64 = 15.0; // ate a proxima desc, todos os itens serao metros
const _VIAV_MARGEM: f64 = 15.0;

const VIAH_LARGURA: f64 = 4.0;
const VIAV_LARGURA: f64 = 4.0;

const _VIAH_PERIMETRO: f64 = 150.0;
const _VIAV_PERIMETRO: f64 = 150.0;

const _CARRO_LARGURA: f64 = 2.0;
const CARRO_COMPRIMENTO: f64 = 4.0;

const VELOCIDADE_MAXIMA: f64 = 200.0 * (1000.0 / 3600.0); // vel maxima de qualquer veiculo em metros por segundo

const ACELERACAO_MAXIMA: f64 = 3.0; // acel max de qualquer veiculo em metros por segundo ao quadrado

const ACELERACAO_MINIMA: f64 = -10.0; // acel min de qualquer veiculo em metros por segundo ao quadrado

// Simula 2 carros ate sairem do perimetro ou colidirem
// retorna se houve colisao ou nao

fn simula_carros(via_carro1: char, acel_carro1: f64, via_carro2: char, acel_carro2: f64) -> bool {
    // Descricao do carro1
    let chassi1: i32 = 1111;                    // identificacao do carro
    let via1: char = via_carro1;                // via deste carro
    let _acel_max1: f64 = ACELERACAO_MAXIMA;    // metros por segundo ao quadrado 
    let _acel_min1: f64 = ACELERACAO_MINIMA;    // metros por segundo ao quadrado
    let vel_max1: f64 =  VELOCIDADE_MAXIMA;     // metros por segundo
    let comprimento1: f64 = CARRO_COMPRIMENTO;  // metros
    let mut pos_atual1: f64 = -80.0;            // metros do cruzamento
    let mut vel_atual1: f64 = 0.0;              // metros por segundo
    let acel_atual1: f64;                        // metros por segundo ao quadrado

    // Descricao do carro2
    let chassi2: i32 = 2222;                    // identificacao do carro
    let via2: char = via_carro2;                // via deste carro
    let _acel_max2: f64 = ACELERACAO_MAXIMA;    // metros por segundo ao quadrado 
    let _acel_min2: f64 = ACELERACAO_MINIMA;    // metros por segundo ao quadrado
    let vel_max2: f64 =  VELOCIDADE_MAXIMA;     // metros por segundo
    let comprimento2: f64 = CARRO_COMPRIMENTO;  // metros
    let mut pos_atual2: f64 = -100.0;           // metros do cruzamento
    let mut vel_atual2: f64 = 0.0;              // metros por segundo
    let acel_atual2: f64;                       // metros por segundo ao quadrado

    acel_atual1 = acel_carro1;
    acel_atual2 = acel_carro2;

    println!("Inicio da simulação");
    let tickms:f64 = 100.0; // tempo que passou em cada tick, milisegundos
    let t: f64 = tickms/1000.0; // tempo em segundos

    loop {
        //Ao final do tick o estado do carro sera atualizado
        sleep(Duration::from_millis(100));

        // atualiza o carro1

        let old_position: f64 = pos_atual1;

        pos_atual1 += vel_atual1 * t + (acel_atual1 * t * t) / 2.0;
        vel_atual1 += acel_atual1 * t;

        // Restricoes carro1
        if pos_atual1 < old_position {      // nao anda para tras
            pos_atual1 = old_position;
        }

        if vel_atual1 < 0.0 {               // nao anda para tras
            vel_atual1 = 0.0;
        }

        if vel_atual1 > vel_max1 {          // trava na velocidade maxima
            vel_atual1 = vel_max1;
        }

        println!("Carro1 {} na posição {} {}, velocidade {}. aceleração {}",
            chassi1, via1, pos_atual1, vel_atual1, acel_atual1);

        // atualiza o carro2

        let old_position: f64 = pos_atual2;

        pos_atual2 += vel_atual2 * t + (acel_atual2 * t * t) / 2.0;
        vel_atual2 += acel_atual2 * t;

        // Restricoes carro1
        if pos_atual2 < old_position {      // nao anda para tras
            pos_atual2 = old_position;
        }

        if vel_atual2 < 0.0 {               // nao anda para tras
            vel_atual2 = 0.0;
        }

        if vel_atual2 > vel_max2 {          // trava na velocidade maxima
            vel_atual2 = vel_max2;
        }

        println!("Carro1 {} na posição {} {}, velocidade {}. aceleração {}",
            chassi2, via2, pos_atual2, vel_atual2, acel_atual2);

        // Detecta colisao na via H

        if via1 == 'H' && via2 == 'H' {
            if colisao_longitudinal(pos_atual1, comprimento1, pos_atual2) {
                println!("Colisão na via H");
                if pos_atual1 > pos_atual2 {
                    println!("O carro2 atingiu a traseira do carro1");
                    } else { println!("O carro1 atingiu a traseira do carro2")}
                return true;
            }
        }

        if via1 == 'V' && via2 == 'V' {
            if colisao_longitudinal(pos_atual1, comprimento1, pos_atual2) {
                println!("Colisão na via V");
                if pos_atual1 > pos_atual2 {
                    println!("O carro2 atingiu a traseira do carro1");
                } else { println!("O carro1 atingiu a traseira do carro2")}
                return true;
            }
        }

        // Detecta colisao no cruzamento
        if via1 != via2 {
            if dentro_cruzamento(pos_atual1, comprimento1, via1) &&
                dentro_cruzamento(pos_atual2, comprimento2, via2) {
                    if pos_atual1 > pos_atual2 {
                        println!("O carro2 atingiu a traseira do carro1");
                        } else { println!("O carro1 atingiu a traseira do carro2")}
                    println!("Colisão dentro do cruzamento");
                    return true;
                }
        }

        // Verifica se o carro 1 saiu do sistema
        if pos_atual1 > comprimento1 + if via1 == 'H' { VIAV_LARGURA + _VIAV_MARGEM} else { VIAH_LARGURA + _VIAV_MARGEM} {
            break;
        }

        // Verifica se o carro2 saiu do sistema
        if pos_atual2 > comprimento2 + if via2 == 'H' { VIAV_LARGURA + _VIAV_MARGEM} else { VIAH_LARGURA + _VIAV_MARGEM} {
            break;
        }
    }

    return false;
}

// Colisao de dois carros ao longo da mesma via

fn colisao_longitudinal(posicao_frente:f64, comprimento:f64, posicao_atras:f64) -> bool {
    return posicao_frente - comprimento <= posicao_atras;
}

fn dentro_cruzamento(posicao:f64, comprimento:f64, via:char) -> bool {
    return posicao > 0.0 &&
        posicao <= comprimento + if via == 'H' {VIAV_LARGURA + _VIAV_MARGEM} else {VIAH_LARGURA + _VIAH_MARGEM};
}

fn main() {
    println!("Inicio do programa");
    let mut entrada = String::new();

    println!("Em qual via o carro 1 estara? H ou V");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();
        let viacarro1: char = entrada.trim().to_uppercase().parse().unwrap();
        if viacarro1 != 'H' && viacarro1 != 'V' {
            println!("Esta via não existe");
            return;
        }
    
    entrada.clear();

    println!("Qual sera a aceleração do carro1? Velocidade maxima = 3.0");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();
        let mut aceleracao_carro1: f64 = entrada.trim().parse().unwrap();
        if aceleracao_carro1 > ACELERACAO_MAXIMA {
            aceleracao_carro1 = ACELERACAO_MAXIMA;
        } else if aceleracao_carro1 < 0.0 {
            aceleracao_carro1 = 0.0
        } else {
            aceleracao_carro1 = aceleracao_carro1.round();
        }

    entrada.clear();

    println!("Qual sera a via do carro2? H ou V");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();
        let viacarro2: char = entrada.trim().to_uppercase().parse().unwrap();
        if viacarro2 != 'H' && viacarro2 != 'V' {
            println!("Esta via não existe");
            return;
        }

    entrada.clear();

    println!("Qual sera a aceleração do carro2? Velocidade maxima = 3.0");
    io::stdin()
        .read_line(&mut entrada)
        .unwrap();
        let mut aceleracao_carro2: f64 = entrada.trim().parse().unwrap();
        if aceleracao_carro2 > ACELERACAO_MAXIMA {
            aceleracao_carro2 = ACELERACAO_MAXIMA;
        } else if aceleracao_carro2 < 0.0 {
            aceleracao_carro2 = 0.0;
        } else {
            aceleracao_carro2 = aceleracao_carro2.round();
        }
    
    simula_carros(viacarro1, aceleracao_carro1, viacarro2,aceleracao_carro2);
    println!("Fim da simulação");
}