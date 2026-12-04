use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut verbose = false;
    let mut archivos: Vec<String> = Vec::new();

    let mut i = 1;      
    while i < args.len() {
        match args[i].as_str() {
            "-v" | "--verbose" => verbose = true,
            "-h" | "--help" => {
                println!("Uso : {} [-v] <archivo>...", args[0]);
                std::process::exit(0);
            }
            arg => archivos.push(arg.to_string()),
        }
        i+= 1;
    }

    if verbose {
        println!("Modo verbose activado");
    }

    if archivos.is_empty() {
        eprintln!("Error: no se especificaron archivos");
        std::process::exit(1);
    }

    for archivo in &archivos {
        println!("Procesando: {}", archivo);
    }
}
