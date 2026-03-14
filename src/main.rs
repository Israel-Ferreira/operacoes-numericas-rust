use std::io;


fn soma(x1: i32, x2: i32) -> i32  {
    return x1 + x2;
}

fn subtracao(x1: i32, x2 : i32) -> i32 {
    return  x1 - x2;
}


fn multiplicacao(x1: i32, x2 : i32) -> i32 {
    return  x1 * x2;
}

fn divisao(x1: i32, x2 : i32) -> f64 {

    if x2 == 0 {
        panic!("Erro: Divisão por zero")
    }

    let x1: f64 = x1 as f64;
    let x2: f64 = x2 as f64;
    

    return x1 / x2;
}




fn main() {
    println!("Hello, world!");

    println!("Qual operação você deseja realizar ?\n1 - Soma\n2 - Subtração\n3 - Multiplicação\n4 - Divisão");
    let mut operacao = String::new();


    io::stdin().read_line(&mut operacao)
        .expect("Falha ao ler a entrada");


    // Usando o sombreamento com a variável operacao
    let operacao: i32 =  operacao.trim().parse()
        .expect("Falha ao realizar o parse da operação");


    let num1 = 2;
    let num2 = 1;


    match operacao {
        1 => println!("O Valor da soma é {}", soma(num1, num2)),
        2 => println!("O Valor da substracao é {}", subtracao(num1, num2)),
        3 => println!("O valor da Multiplicação é {}", multiplicacao(num1, num2)),
        4 => println!("O Valor da Divisão é {}", divisao(num1,num2)),
        _ => println!("Operação Inexistente")
    }
}
