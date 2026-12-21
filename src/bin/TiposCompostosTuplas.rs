fn main() {
    let fileira_antiga: (i32, &str, bool) = (18, "Isaque", true); // Uma tupla é uma estrutura de dados que agrupa vários valores de tipos diferentes em uma única variável, com tamanho fixo.
    let (idade, nome, status) = fileira_antiga; // desfragmentacao da tupla fazendo cada item dela ter sua propria variavel
    let fileira_char = (idade, nome, status, 'A'); // criando uma tupla maior utilizando cada item da desfragmentacao da tupla anterior
    let fileira_nome_status = (fileira_antiga.1, fileira_antiga.2); // selecionando itens especificos de uma tupla

    println!("Filera_char {:?}", fileira_char);
    println!("Fileira_Nome_Status: {:?}", fileira_nome_status);
    println!("Fileira_Nome_Status checando dado por dado: {} , {}", fileira_nome_status.0, fileira_nome_status.1); // para ficar sem as "" acesse o item diretamente pelo indice
    println!("Idade: {}", idade);
    println!("{}", fileira_antiga.2); // tuplas utilizam . para especificar determinado item da tupla que queira pegar

    println!("Tupla vazia: {:?}", ()); // uma tupla vazia e chamada de unit, representa um valor vazio
    println!("{nome}");
}