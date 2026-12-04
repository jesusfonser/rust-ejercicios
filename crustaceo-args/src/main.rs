use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    
    println!("Número de argumentos: {}", args.len()-1);

    for (i, arg) in args.iter().enumerate() {
        if i == 0{
            println!("[0] Ejecutable: {}", arg);
        } else {
            println!("[{}] Argumento: {}", i, arg);
        }
    }
}
