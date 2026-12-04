use colored::*;
use std::env;
use std::fs::File;
use std::io::{self, Read};
use std::process;

#[derive(Debug, Default)]
struct Stats {
    lineas: usize,
    palabras: usize,
    caracteres: usize,
    bytes: usize,
}

impl Stats {
    fn sumar(&mut self, otro: &Stats) {
        self.lineas += otro.lineas;
        self.palabras += otro.palabras;
        self.caracteres += otro.caracteres;
        self.bytes += otro.bytes;
    }
}

fn contar(contenido: &str) -> Stats {
    let lineas = contenido.lines().count();
    let palabras = contenido.split_whitespace().count();
    let caracteres = contenido.chars().count();
    let bytes = contenido.len();

    Stats {
        lineas,
        palabras,
        caracteres,
        bytes,
    }
}

fn leer_archivo(ruta: &str) -> io::Result<String> {
    let mut archivo = File::open(ruta)?;
    let mut contenido = String::new();
    archivo.read_to_string(&mut contenido)?;
    Ok(contenido)
}

fn leer_stdin() -> io::Result<String> {
    let mut buffer = String::new();
    io::stdin().read_to_string(&mut buffer)?;
    Ok(buffer)
}

fn formatear_stats(nombre: &str, stats: &Stats, es_total: bool) -> String {
    let linea_stats = format!(
        "{:>8} {:>8} {:>8} {:>8}",
        stats.lineas,
        stats.palabras,
        stats.caracteres,
        stats.bytes
    );

    if es_total {
        format!(
            "{} {:>8}",
            linea_stats.bold().cyan(),
            nombre.bold().cyan()
        )
    } else if nombre.is_empty(){
        format!("{}", linea_stats.green())
    } else {
        format!(
            "{} {:>8}",
            linea_stats.green(),
            nombre.yellow()
        )
    }
}

fn mostrar_ayuda(){
    println!("crustaceo-stats 0.1.0");
    println!("Calcula estadísticas de archivos: líneas, palabras, caracteres y bytes");
    println!();
    println!("{}", "USO:".bold().underline());
    println!("  crustaceo-stats [OPCIONES] [ARCHIVO...]");
    println!("  crustaceo-stats [OPCIONES] (lee de stdin)");
    println!();
    println!("{}", "OPCIONES:".bold().underline());
    println!("  -h, --help     Muestra esta ayuda y sale");
    println!("  -t, --total    Muestra solo el total (no por archivo)");
    println!();
    println!("{}", "EJEMPLOS:".bold().underline());
    println!("  crustaceo-stats archivo.txt");
    println!("  crustaceo-stats *.txt");
    println!("  cat archivo.txt | crustaceo-stats");
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().collect();
    let mut solo_total = false;
    let mut archivos: Vec<String> = Vec::new();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                mostrar_ayuda();
                process::exit(0);
            }
            "-t" | "--total" => solo_total = true,
            arg if arg.starts_with("-") => {
                eprintln!("Error: opción desconocida '{}'", arg);
                eprintln!("Uso: {} [-h] [-t] [ARCHIVO...]", args[0]);
                process::exit(1);
            }
            arg => archivos.push(arg.to_string()),
        }
        i += 1;
    }

    if archivos.is_empty() {
        let contenido = leer_stdin()?;
        let stats = contar(&contenido);
        println!("{}", formatear_stats("", &stats, false));
    } else {
        let mut total = Stats::default();
        let mut stats_por_archivo: Vec<(String, Stats)> = Vec::new();
        for ruta in &archivos {
            match leer_archivo(ruta){
                Ok(contenido) => {
                    let stats = contar(&contenido);
                    total.sumar(&stats);
                    if !solo_total {
                        stats_por_archivo.push((ruta.clone(), stats));
                    }
                }
                Err(e) => {
                    eprintln!("{}: {}: {}", "Error".red().bold(), ruta.yellow(), e);
                }
            }
        }
    
        if !solo_total {
            for (ruta, stats) in &stats_por_archivo {
                println!("{}", formatear_stats(ruta,stats, false));
            }

            if archivos.len() > 1 {
                println!("{}", formatear_stats("total", &total, true));
            }
        }
    
    }
    Ok(())
}