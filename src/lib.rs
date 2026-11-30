//! La Santa Biblia católica (73 libros) como datos de Rust: Reina-Valera 1909 más los
//! siete deuterocanónicos de la Biblia libre Latinoamericano, ambos de dominio público.
//!
//! ```
//! let juan = biblia_rs::libro("Juan").unwrap();
//! assert!(juan.versiculo(3, 16).unwrap().starts_with("Porque de tal manera amó Dios al mundo"));
//! ```
//!
//! El texto está escrito en `src/texto.rs` byte a byte en binario (`0b01000101`...).
//! [`bin`] lo convierte a `&str` durante la compilación: si un byte no es UTF-8 válido,
//! el crate no compila. En ejecución no se decodifica nada.

#![no_std]
#![forbid(unsafe_code)]

mod texto;

/// Convierte bytes UTF-8 a texto en tiempo de compilación (se usa en `static`).
/// Un byte inválido es un error de compilación, no de ejecución.
const fn bin(bytes: &'static [u8]) -> &'static str {
    match core::str::from_utf8(bytes) {
        Ok(texto) => texto,
        Err(_) => panic!("la Biblia en binario tiene un byte UTF-8 inválido"),
    }
}

/// Un libro de la Biblia. Capítulos y versículos se cuentan desde 1 en [`Libro::versiculo`].
#[derive(Debug)]
pub struct Libro {
    /// Abreviatura de tres caracteres (GEN, JOH, REV...).
    pub abrev: &'static str,
    /// Nombre en español (Génesis, Juan, Apocalipsis...).
    pub nombre: &'static str,
    /// `capitulos[c][v]` es el texto del capítulo c+1, versículo v+1.
    pub capitulos: &'static [&'static [&'static str]],
}

impl Libro {
    /// Texto de un versículo, o `None` si el capítulo o el versículo no existen.
    /// Algunos versículos vienen vacíos en la fuente (Números 12:16 y 29:40, 1 Samuel 23:29 y
    /// varios de Eclesiástico): devuelven `Some("")`.
    pub fn versiculo(&self, capitulo: usize, versiculo: usize) -> Option<&'static str> {
        let versiculos = self.capitulos.get(capitulo.checked_sub(1)?)?;
        versiculos.get(versiculo.checked_sub(1)?).copied()
    }
}

/// Los 73 libros en orden católico, de Génesis a Apocalipsis.
pub fn libros() -> &'static [Libro] {
    &texto::LIBROS
}

/// Busca un libro por nombre ("Juan", "1 Samuel") o abreviatura ("JOH"), sin importar mayúsculas.
pub fn libro(nombre: &str) -> Option<&'static Libro> {
    let buscado = nombre.trim();
    libros()
        .iter()
        .find(|l| iguales_sin_mayusculas(l.nombre, buscado) || iguales_sin_mayusculas(l.abrev, buscado))
}

/// Compara sin importar mayúsculas (incluye letras acentuadas) y sin reservar memoria.
fn iguales_sin_mayusculas(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}
