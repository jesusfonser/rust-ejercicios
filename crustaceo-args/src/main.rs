use std::fs::File;
use std::io::Read;

fn main(){
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Uso: {} <archivo>", args[0]);
        std::process::exit(1);
    }

    let mut archivo = match File::open(&args[1]){
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error al abrir '{}': {}", args[1], e);
            std::process::exit(1);
        }
    };

    let mut contenido = String::new();
    match archivo.read_to_string(&mut contenido) {
        Ok(_) => println!("{}", contenido),
        Err(e) => {
            eprintln!("Error al leer '{}': {}", args[1], e);
            std::process::exit(1);
        }
    }
}