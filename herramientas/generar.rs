//! Genera src/texto.rs a partir de datos/spaRV1909_vpl.txt (un versículo por línea:
//! "GEN 1:1 texto"), con cada versículo escrito en bytes binarios (0b...).
//! Uso (desde la raíz; no depende del crate, así repara un texto.rs dañado):
//!   rustc -O herramientas/generar.rs -o target/generar && target/generar
use std::fmt::Write as _;
use std::fs;

const NOMBRES: [(&str, &str); 66] = [
    ("GEN", "Génesis"), ("EXO", "Éxodo"), ("LEV", "Levítico"), ("NUM", "Números"),
    ("DEU", "Deuteronomio"), ("JOS", "Josué"), ("JDG", "Jueces"), ("RUT", "Rut"),
    ("1SA", "1 Samuel"), ("2SA", "2 Samuel"), ("1KI", "1 Reyes"), ("2KI", "2 Reyes"),
    ("1CH", "1 Crónicas"), ("2CH", "2 Crónicas"), ("EZR", "Esdras"), ("NEH", "Nehemías"),
    ("EST", "Ester"), ("JOB", "Job"), ("PSA", "Salmos"), ("PRO", "Proverbios"),
    ("ECC", "Eclesiastés"), ("SOL", "Cantares"), ("ISA", "Isaías"), ("JER", "Jeremías"),
    ("LAM", "Lamentaciones"), ("EZE", "Ezequiel"), ("DAN", "Daniel"), ("HOS", "Oseas"),
    ("JOE", "Joel"), ("AMO", "Amós"), ("OBA", "Abdías"), ("JON", "Jonás"),
    ("MIC", "Miqueas"), ("NAH", "Nahum"), ("HAB", "Habacuc"), ("ZEP", "Sofonías"),
    ("HAG", "Hageo"), ("ZEC", "Zacarías"), ("MAL", "Malaquías"), ("MAT", "Mateo"),
    ("MAR", "Marcos"), ("LUK", "Lucas"), ("JOH", "Juan"), ("ACT", "Hechos"),
    ("ROM", "Romanos"), ("1CO", "1 Corintios"), ("2CO", "2 Corintios"), ("GAL", "Gálatas"),
    ("EPH", "Efesios"), ("PHI", "Filipenses"), ("COL", "Colosenses"),
    ("1TH", "1 Tesalonicenses"), ("2TH", "2 Tesalonicenses"), ("1TI", "1 Timoteo"),
    ("2TI", "2 Timoteo"), ("TIT", "Tito"), ("PHM", "Filemón"), ("HEB", "Hebreos"),
    ("JAM", "Santiago"), ("1PE", "1 Pedro"), ("2PE", "2 Pedro"), ("1JO", "1 Juan"),
    ("2JO", "2 Juan"), ("3JO", "3 Juan"), ("JUD", "Judas"), ("REV", "Apocalipsis"),
];

fn main() {
    let fuente = fs::read_to_string("datos/spaRV1909_vpl.txt").expect("falta datos/spaRV1909_vpl.txt");

    // libros[i][capítulo][versículo], en el orden en que vienen.
    let mut libros: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    for (n, linea) in fuente.lines().enumerate() {
        let mut partes = linea.splitn(3, ' ');
        let abrev = partes.next().unwrap();
        let referencia = partes.next().unwrap_or_else(|| panic!("línea {}: sin referencia", n + 1));
        let texto = partes.next().unwrap_or("").trim();
        let (cap, vers) = referencia.split_once(':').expect("referencia sin ':'");
        let (cap, vers): (usize, usize) = (cap.parse().unwrap(), vers.parse().unwrap());

        if libros.last().map(|(a, _)| a.as_str()) != Some(abrev) {
            libros.push((abrev.to_string(), Vec::new()));
        }
        let capitulos = &mut libros.last_mut().unwrap().1;
        if cap == capitulos.len() + 1 {
            capitulos.push(Vec::new());
        }
        assert_eq!(cap, capitulos.len(), "línea {}: capítulo fuera de orden", n + 1);
        let versiculos = capitulos.last_mut().unwrap();
        assert_eq!(vers, versiculos.len() + 1, "línea {}: versículo fuera de orden", n + 1);
        versiculos.push(texto.to_string());
    }
    assert_eq!(libros.len(), 66, "se esperaban 66 libros");

    let mut salida = String::from(
        "// Reina-Valera 1909 (dominio público), fuente: ebible.org.\n\
         // Generado por herramientas/generar.rs. No editar a mano.\n\
         // Texto en binario: cada versículo son sus bytes UTF-8 escritos en 0b.\n\
         use crate::{Libro, bin};\n\n\
         pub static LIBROS: [Libro; 66] = [\n",
    );
    for ((abrev, capitulos), (abrev_esperada, nombre)) in libros.iter().zip(NOMBRES) {
        assert_eq!(abrev, abrev_esperada, "orden de libros distinto al esperado");
        writeln!(salida, "    Libro {{ abrev: {abrev:?}, nombre: {nombre:?}, capitulos: &[").unwrap();
        for versiculos in capitulos {
            salida.push_str("        &[\n");
            for texto in versiculos {
                // Cada byte UTF-8 como literal binario; lib.rs lo decodifica al compilar.
                salida.push_str("            bin(&[");
                for byte in texto.bytes() {
                    write!(salida, "{byte:#010b},").unwrap();
                }
                salida.push_str("]),\n");
            }
            salida.push_str("        ],\n");
        }
        salida.push_str("    ] },\n");
    }
    salida.push_str("];\n");

    fs::write("src/texto.rs", salida).expect("no se pudo escribir src/texto.rs");
    println!("src/texto.rs generado: {} libros", libros.len());
}
