//! Genera src/texto.rs a partir de las fuentes en datos/ (un versículo por línea:
//! "GEN 1:1 texto"), con cada versículo escrito en bytes binarios (0b...).
//! Los 73 libros salen en el orden católico de la Nova Vulgata.
//! Uso (desde la raíz; no depende del crate, así repara un texto.rs dañado):
//!   rustc -O herramientas/generar.rs -o target/generar && target/generar
use std::fmt::Write as _;
use std::fs;

const FUENTES: [&str; 2] = ["datos/spaRV1909_vpl.txt", "datos/spaBLL_deuterocanonicos_vpl.txt"];

/// Orden católico (Nova Vulgata): los deuterocanónicos van en su sitio, no en un apéndice.
const NOMBRES: [(&str, &str); 73] = [
    ("GEN", "Génesis"), ("EXO", "Éxodo"), ("LEV", "Levítico"), ("NUM", "Números"),
    ("DEU", "Deuteronomio"), ("JOS", "Josué"), ("JDG", "Jueces"), ("RUT", "Rut"),
    ("1SA", "1 Samuel"), ("2SA", "2 Samuel"), ("1KI", "1 Reyes"), ("2KI", "2 Reyes"),
    ("1CH", "1 Crónicas"), ("2CH", "2 Crónicas"), ("EZR", "Esdras"), ("NEH", "Nehemías"),
    ("TOB", "Tobías"), ("JDT", "Judit"), ("EST", "Ester"), ("1MA", "1 Macabeos"),
    ("2MA", "2 Macabeos"), ("JOB", "Job"), ("PSA", "Salmos"), ("PRO", "Proverbios"),
    ("ECC", "Eclesiastés"), ("SOL", "Cantares"), ("WIS", "Sabiduría"), ("SIR", "Eclesiástico"),
    ("ISA", "Isaías"), ("JER", "Jeremías"), ("LAM", "Lamentaciones"), ("BAR", "Baruc"),
    ("EZE", "Ezequiel"), ("DAN", "Daniel"), ("HOS", "Oseas"),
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
    // abrev -> capítulos -> versículos, de todas las fuentes.
    let mut libros: Vec<(String, Vec<Vec<String>>)> = Vec::new();
    for ruta in FUENTES {
        let fuente = fs::read_to_string(ruta).unwrap_or_else(|_| panic!("falta {}", ruta));
        for (n, linea) in fuente.lines().enumerate() {
            let mut partes = linea.splitn(3, ' ');
            let abrev = partes.next().unwrap();
            let referencia = partes.next().unwrap_or_else(|| panic!("{ruta}:{}: sin referencia", n + 1));
            let texto = partes.next().unwrap_or("").trim();
            let (cap, vers) = referencia.split_once(':').expect("referencia sin ':'");
            let (cap, vers): (usize, usize) = (cap.parse().unwrap(), vers.parse().unwrap());

            if libros.last().map(|(a, _)| a.as_str()) != Some(abrev) {
                assert!(libros.iter().all(|(a, _)| a != abrev), "{ruta}:{}: {abrev} repetido", n + 1);
                libros.push((abrev.to_string(), Vec::new()));
            }
            let capitulos = &mut libros.last_mut().unwrap().1;
            if cap == capitulos.len() + 1 {
                capitulos.push(Vec::new());
            }
            assert_eq!(cap, capitulos.len(), "{ruta}:{}: capítulo fuera de orden", n + 1);
            let versiculos = capitulos.last_mut().unwrap();
            assert!(vers > versiculos.len(), "{ruta}:{}: versículo fuera de orden", n + 1);
            // Si la fuente salta números (Eclesiástico omite algunos), quedan vacíos.
            versiculos.resize(vers - 1, String::new());
            versiculos.push(texto.to_string());
        }
    }
    assert_eq!(libros.len(), NOMBRES.len(), "se esperaban {} libros", NOMBRES.len());

    let mut salida = String::from(
        "// Reina-Valera 1909 y deuterocanónicos de la Biblia libre Latinoamericano\n\
         // (ambos de dominio público), fuente: ebible.org.\n\
         // Generado por herramientas/generar.rs. No editar a mano.\n\
         // Texto en binario: cada versículo son sus bytes UTF-8 escritos en 0b.\n\
         use crate::{Libro, bin};\n\n\
         pub static LIBROS: [Libro; 73] = [\n",
    );
    for (abrev, nombre) in NOMBRES {
        let (_, capitulos) = libros.iter().find(|(a, _)| a == abrev).unwrap_or_else(|| panic!("falta {}", abrev));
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
