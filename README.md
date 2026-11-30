<div align="center">

```text
╔══════════════════════════════════════════════════════════════════════════╗
║                                                                          ║
║               S A N C T A   B I B L I A   ·   M M X X V I                ║
║                                                                          ║
║                                 ╭──────╮                                 ║
║            +                ╭───╯ ·  · ╰───╮                             ║
║                             │ ·    ··    · │                  ·          ║
║                             ╰─╮          ╭─╯                             ║
║                               │ 01001001 │                               ║
║      ·                        │ 01001110 │                               ║
║                         ╲     │ 01010010 │     ╱                  +      ║
║                           ╲   │ 01001001 │   ╱                           ║
║               ╭────╮        ╲ │          │ ╱        ╭────╮               ║
║               │    ╰──────────╯          ╰──────────╯    │               ║
║             ╭─╯                  ╭────╮                  ╰─╮             ║
║             │  ·     01001100   ╭╯ ·· ╰╮   01000100     ·  │             ║
║             │ · ·    01010101   │  ΧΡ  │   01000101    · · │             ║
║             │  ·     01011000   ╰╮ ·· ╭╯   01001001     ·  │             ║
║             ╰─╮                  ╰────╯                  ╭─╯             ║
║               │    ╭──────────╮          ╭──────────╮    │               ║
║               ╰────╯        ╱ │          │ ╲        ╰────╯               ║
║                           ╱   │ 01000001 │   ╲                           ║
║                         ╱     │ 01001100 │     ╲                         ║
║                               │ 01000101 │                               ║
║       +                       │ 01001100 │                               ║
║                               │ 01010101 │                     ·         ║
║                               │ 01011001 │                               ║
║                               │ 01000001 │                   +           ║
║          ·                 ╭──┴──────────┴──╮                            ║
║                        ╭───╯                ╰───╮                        ║
║                    ╭───╯                        ╰───╮                    ║
║                ────╯                                ╰────                ║
║                                                                          ║
║             I N R I   ·   L U X   D E I   ·   A L E L U Y A              ║
║                                                                          ║
╚══════════════════════════════════════════════════════════════════════════╝
```

# ✝ Sancta Biblia RS 🦀

### *La Santa Biblia católica, 73 libros, escrita bit a bit en Rust.*
#### Memory-safe por la gracia del Borrow Checker.

![versículos](https://img.shields.io/badge/vers%C3%ADculos-35%20208-d4a85a?style=for-the-badge)
![unsafe](https://img.shields.io/badge/pecados%20(unsafe)-0-2ea44f?style=for-the-badge)
![no_std](https://img.shields.io/badge/no__std-ni%20la%20std%20necesita-6e5494?style=for-the-badge)
![decodificada](https://img.shields.io/badge/decodificada-en%20tiempo%20de%20gracia-b7410e?style=for-the-badge)
![canon](https://img.shields.io/badge/canon-cat%C3%B3lico%20(73%20libros)-8b0000?style=for-the-badge)
![texto](https://img.shields.io/badge/texto-Dominio%20P%C3%BAblico%20(y%20Divino)-lightgrey?style=for-the-badge)

**Ad Maiorem Ferris Gloriam**

</div>

---

> *«EN el principio crió Dios los cielos y la tierra.»* — Génesis 1:1
>
> *«EN el principio fué `cargo new`, y el `Cargo.toml` estaba vacío.»* — Rustáceos 1:1 (apócrifo)

---

## 📜 Anuncio a los fieles

Hermanos y hermanas en `Ok(())`:

Durante siglos la Palabra se copió a mano, después en imprenta, después en PDF.
**Hoy la copiamos en binario.** Cada una de las letras de los **73 libros** del canon católico
y sus **35 208 versículos** está escrita en `src/texto.rs` como un byte en unos y ceros:

```rust
bin(&[0b01000101,0b01001110,0b00100000,0b01100101,0b01101100, /* … */]),
//    E          N          ␣          e          l   principio crió Dios…
```

Y aquí ocurre el **milagro**: ninguna línea de código decodifica la Biblia en ejecución.
La decodifica **el compilador**, en una `const fn`, antes de que el programa exista.
Cuando corres el binario, la Palabra ya está ahí: validada, inmutable y `'static`, como debe ser.

## ⛪ Así se ve el templo

```bash
cargo run --release
```

```
 ✝  S A N T A   B I B L I A                                          Reina-Valera 1909
╭─── Antiguo Testamento ───╮╭──────────────────── Salmos · Capítulo 23 ────────────────────╮
│  Ester              10   ││                                                              │
│  1 Macabeos         16   ││  ¹ Salmo de David. JEHOVÁ es mi pastor; nada me faltará.     │
│  2 Macabeos         15   ││  ² En lugares de delicados pastos me hará yacer: junto á     │
│  Job                42   ││  aguas de reposo me pastoreará.                              │
│❯ Salmos            150   ││  ³ Confortará mi alma; guiaráme por sendas de justicia por   │
│  Proverbios         31   ││  amor de su nombre.                                          │
│  Eclesiastés        12   ││  ⁴ Aunque ande en valle de sombra de muerte, no temeré mal   │
│  Cantares            8   ││  alguno; porque tú estarás conmigo: tu vara y tu cayado me   │
│  Sabiduría          19   ││  infundirán aliento.                                         │
│  Eclesiástico       51   ││                                                              │
│  Isaías             66   ││  23 de 150  ─────────────────────────────────────            │
╰──────────────────────────╯╰──────────────────────────────────────────────────────────────╯
        ↑↓  elegir libro   Enter  leer   ←→  capítulo   1-9  ir a capítulo   q  salir
```

En la terminal brilla en **dorado sobre fondo de catedral a medianoche**, con los números
de versículo en superíndice, como en las Biblias de verdad.

| Tecla | Liturgia |
|---|---|
| `↑` `↓` | Elegir libro, o desplazarse por el capítulo |
| `Enter` | Entrar a leer |
| `←` `→` | Capítulo anterior / siguiente (de Nehemías pasa a Tobías y de Malaquías a Mateo, como manda la Nova Vulgata) |
| `2` `3` `Enter` | Ir directo al capítulo 23 |
| `Espacio` / `Re Pág` | Avanzar o retroceder de 10 en 10 |
| `Tab` / `Esc` | Cambiar de panel / volver a los libros |
| `q` | Ite, missa est |

## 🕊️ El Credo del Rustáceo

> Creo en un solo Compilador, todopoderoso,
> creador del binario y del ejecutable,
> de todo lo `Some` y lo `None`.
>
> Creo que toda referencia tiene un dueño,
> que nadie presta `&mut` dos veces,
> y que lo que se suelta, se libera en paz con `Drop`.
>
> Creo que `null` no tiene cabida en el Reino,
> que el `unsafe` es tentación,
> y que el `panic!` en producción es tinieblas.
>
> Espero la compilación de los crates
> y la vida del binario en `--release`.
>
> **`Ok(())`.**

## 🗿 Los Diez Mandamientos del Borrow Checker

1. **No tendrás otro dueño delante de mí.** *(Ownership)*
2. **No tomarás el nombre de `unsafe` en vano.** Este crate lo cumple a la fuerza: `#![forbid(unsafe_code)]`.
3. **Santificarás el `cargo fmt`.**
4. **Honrarás tus lifetimes**, para que tus referencias se alarguen sobre la tierra.
5. **No matarás** el proceso con `.unwrap()` sin razón.
6. **No cometerás data races.**
7. **No robarás** una referencia mutable mientras otro la presta.
8. **No levantarás falso `Ok`** contra tu prójimo.
9. **No codiciarás el garbage collector** de tu vecino.
10. **No desearás `null`**, ni en pensamiento ni en `Option` sin desenvolver.

## 🍷 Los Siete Sacramentos

| Sacramento | Comando | Efecto espiritual |
|---|---|---|
| Bautismo | `cargo new` | Nace un crate, limpio de todo pecado y de toda dependencia |
| Confirmación | `cargo check` | El compilador confirma tu fe sin hacer el binario |
| Eucaristía | `cargo run` | Comunión con el ejecutable |
| Penitencia | `cargo clippy` | Confiesas tus warnings y recibes consejo |
| Unción de los enfermos | `cargo fix` | Para el código que ya no se puede levantar solo |
| Orden sacerdotal | `cargo publish` | Tu crate es enviado al mundo (crates.io) |
| Matrimonio | `cargo add` | Unión para toda la vida… o hasta el próximo `cargo update` |

## ✨ Milagros verificados

**1. El milagro del bit pecador.** Si un solo byte de la Biblia se corrompe, el programa **no nace**.
Lo comprobamos cambiando la «E» de «EN el principio» por un byte inválido:

```
error[E0080]: evaluation panicked: la Biblia en binario tiene un byte UTF-8 inválido
```

El compilador excomulga el error antes de que llegue a tu terminal. Amén.

**2. El milagro de los cero costos.** En ejecución no se decodifica nada. Ni un ciclo de CPU.
La Palabra ya fue revelada durante la compilación.

**3. El milagro del `no_std`.** La biblioteca no depende ni de la biblioteca estándar de Rust.
Vive de fe, de `core` y de nada más.

**4. La penitencia (sí, hay costo).** `src/texto.rs` pesa **49,9 MB** de unos y ceros.
Compilar desde cero tarda unos 17 segundos y pide unos 2,4 GB de RAM.
Considéralo tu ayuno de Cuaresma. Después queda en caché y no vuelve a compilarse.

## 🛐 El camino de la salvación

```mermaid
flowchart LR
    A["📜 RV1909 + deuterocanónicos<br/>datos/*_vpl.txt"] -->|herramientas/generar.rs| B["0️⃣1️⃣ Bytes en binario<br/>src/texto.rs"]
    B -->|"const fn bin()<br/>en tiempo de compilación"| C["✝ &'static str<br/>validado UTF-8"]
    C -->|cargo run --release| D["⛪ El templo<br/>(la TUI)"]
    B -.->|"un bit pecador"| E["🔥 error[E0080]<br/>no compila"]
```

## 📖 Para los que quieren usar la Palabra en su propio código

```rust
let juan = biblia_rs::libro("Juan").unwrap();          // también "juan" o "JOH"
assert!(juan.versiculo(3, 16).unwrap().starts_with("Porque de tal manera amó Dios al mundo"));

for libro in biblia_rs::libros() {                     // los 73, de Génesis a Apocalipsis
    println!("{}: {} capítulos", libro.nombre, libro.capitulos.len());
}
```

- `libros()` → los 73 libros en orden católico (Tobías después de Nehemías, Baruc después de Lamentaciones…).
- `libro(nombre)` → busca por nombre en español o abreviatura, sin importar mayúsculas (también con tildes: «ÉXODO» = «éxodo»).
- `Libro::versiculo(capitulo, versiculo)` → `Option<&'static str>`, contando desde 1.

### Regenerar la Palabra

Si cambias el texto fuente, el generador vuelve a escribir los unos y ceros.
Se compila **aparte** del crate a propósito: así puede reparar un `texto.rs` dañado aunque el crate ya no compile.

```bash
rustc -O herramientas/generar.rs -o target/generar && target/generar
```

### Pruebas

```bash
cargo test
```

Diecisiete tests, de comportamiento: conteos, versículos conocidos, búsqueda, navegación del lector y lo que de verdad se dibuja en pantalla.

## 😇 Confesión (herejías conocidas)

Este proyecto confiesa sus pecados, porque *«el que encubre sus pecados, no prosperará»* (Proverbios 28:13):

- **Dos traducciones en un solo canon.** La Reina-Valera 1909 es protestante y no trae los deuterocanónicos.
  Tobías, Judit, 1 y 2 Macabeos, Sabiduría, Eclesiástico y Baruc vienen de la **Biblia libre Latinoamericano**,
  una traducción moderna que sus autores todavía llaman *borrador*. Por eso esos siete libros no dicen «vió» ni «á»:
  se nota el salto de siglo. El lector avisa en la cabecera qué edición estás leyendo.
- **Faltan las partes griegas de Ester y Daniel** (la oración de Ester, Susana, Bel y el dragón).
  Siguen en el backlog. Se aceptan PR, con su debida absolución.
- **Eclesiástico salta números.** La fuente no trae algunos versículos que solo están en la Vulgata latina
  (por ejemplo 26:20-27). Quedan vacíos para no correr la numeración de los demás.
- **Versículos vacíos.** Números 12:16, Números 29:40 y 1 Samuel 23:29 vienen vacíos en la RV1909,
  porque su texto va unido al versículo de al lado. El lector lo dice con honestidad: *(sin texto en esta edición)*.
- **Ortografía de 1909.** «Fué», «vió», «á» en los 66 libros de la RV. No es un bug: es la reverencia por el original.

## 📿 Fuente

- **Santa Biblia — Reina Valera 1909**, dominio público: los 66 libros protocanónicos.
- **Biblia libre Latinoamericano** (borrador), dominio público: los 7 deuterocanónicos.

Ambas tomadas de [eBible.org](https://ebible.org/Scriptures/). El orden de los libros es el de la Nova Vulgata, la Biblia oficial del Vaticano.

## ⚖️ Licencia

El código está bajo licencia [MIT](LICENSE): úsalo, cópialo y predícalo libremente.
El texto bíblico es de dominio público, como la Palabra debe ser.

---

<div align="center">

*«Bienaventurado el que lee, y los que oyen las palabras de esta profecía»* — Apocalipsis 1:3

**Ite, cargo est.** 🦀✝

</div>
