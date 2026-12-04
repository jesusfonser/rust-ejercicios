use std::io::{self, BufRead};

fn main() {
    let stdin = io::stdin();
    let mut lineas = 0;

    for linea in stdin.lock().lines() {
        match linea {
            Ok(texto) => {
                lineas += 1;
                println!("{}: {}", lineas, texto);
            }
            Err(e) => {
                eprintln!("Error leyendo stdin: {}", e);
                std::process::exit(1);
            }
        }
    }

    eprintln!("Total líneas leídas: {}", lineas);
}
