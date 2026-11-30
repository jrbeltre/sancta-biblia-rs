//! Lector de la Biblia en la terminal. Uso: cargo run --release
use biblia_rs::{Libro, libros};
use ratatui::{
    DefaultTerminal, Frame,
    crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    layout::{Constraint, Flex, Layout, Margin, Rect},
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{
        Block, BorderType, LineGauge, List, ListItem, ListState, Padding, Paragraph, Scrollbar,
        ScrollbarOrientation, ScrollbarState, Wrap,
    },
};

const ORO: Color = Color::Rgb(212, 168, 90);
const CREMA: Color = Color::Rgb(232, 220, 196);
const TENUE: Color = Color::Rgb(122, 116, 104);
const FONDO: Color = Color::Rgb(24, 22, 30);
const FONDO_SELECCION: Color = Color::Rgb(56, 46, 36);
/// Índice de Mateo: desde aquí empieza el Nuevo Testamento.
const PRIMER_LIBRO_NT: usize = 46;
/// Libros que vienen de la Biblia libre Latinoamericano (el resto es Reina-Valera 1909).
const DEUTEROCANONICOS: [&str; 7] = ["TOB", "JDT", "1MA", "2MA", "WIS", "SIR", "BAR"];
const ANCHO_LECTURA: u16 = 76;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Panel {
    Libros,
    Lectura,
}

struct Lector {
    libro: usize,
    /// Desde 0.
    capitulo: usize,
    desplazamiento: u16,
    /// Lo calcula `dibujar` según el tamaño de la ventana.
    max_desplazamiento: u16,
    foco: Panel,
    /// Número de capítulo que se está escribiendo.
    numero: String,
    salir: bool,
}

impl Lector {
    fn nuevo() -> Self {
        Self {
            libro: 0,
            capitulo: 0,
            desplazamiento: 0,
            max_desplazamiento: 0,
            foco: Panel::Libros,
            numero: String::new(),
            salir: false,
        }
    }

    fn libro(&self) -> &'static Libro {
        &libros()[self.libro]
    }

    fn tecla(&mut self, codigo: KeyCode) {
        match codigo {
            KeyCode::Char('q') => self.salir = true,
            KeyCode::Char(c) if c.is_ascii_digit() && self.numero.len() < 3 => self.numero.push(c),
            KeyCode::Backspace => {
                self.numero.pop();
            }
            KeyCode::Esc if !self.numero.is_empty() => self.numero.clear(),
            KeyCode::Esc => self.foco = Panel::Libros,
            KeyCode::Enter if !self.numero.is_empty() => self.ir_al_capitulo_escrito(),
            KeyCode::Enter => self.foco = Panel::Lectura,
            KeyCode::Tab | KeyCode::BackTab => {
                self.foco = match self.foco {
                    Panel::Libros => Panel::Lectura,
                    Panel::Lectura => Panel::Libros,
                }
            }
            KeyCode::Right => self.siguiente_capitulo(),
            KeyCode::Left => self.anterior_capitulo(),
            KeyCode::Up => match self.foco {
                Panel::Libros => self.elegir_libro(self.libro.saturating_sub(1)),
                Panel::Lectura => self.desplazar(-1),
            },
            KeyCode::Down => match self.foco {
                Panel::Libros => self.elegir_libro((self.libro + 1).min(libros().len() - 1)),
                Panel::Lectura => self.desplazar(1),
            },
            KeyCode::PageUp => self.desplazar(-10),
            KeyCode::PageDown | KeyCode::Char(' ') => self.desplazar(10),
            _ => {}
        }
    }

    fn elegir_libro(&mut self, indice: usize) {
        if indice != self.libro {
            self.libro = indice;
            self.capitulo = 0;
            self.desplazamiento = 0;
        }
    }

    fn ir_al_capitulo_escrito(&mut self) {
        if let Ok(n) = self.numero.parse::<usize>()
            && (1..=self.libro().capitulos.len()).contains(&n)
        {
            self.capitulo = n - 1;
            self.desplazamiento = 0;
            self.foco = Panel::Lectura;
        }
        self.numero.clear();
    }

    /// Pasa al siguiente capítulo; al final de un libro sigue con el próximo.
    fn siguiente_capitulo(&mut self) {
        if self.capitulo + 1 < self.libro().capitulos.len() {
            self.capitulo += 1;
        } else if self.libro + 1 < libros().len() {
            self.libro += 1;
            self.capitulo = 0;
        }
        self.desplazamiento = 0;
    }

    /// Vuelve al capítulo anterior; al inicio de un libro va al último del libro previo.
    fn anterior_capitulo(&mut self) {
        if self.capitulo > 0 {
            self.capitulo -= 1;
        } else if self.libro > 0 {
            self.libro -= 1;
            self.capitulo = self.libro().capitulos.len() - 1;
        }
        self.desplazamiento = 0;
    }

    fn desplazar(&mut self, lineas: i32) {
        let nuevo = (self.desplazamiento as i32 + lineas).clamp(0, self.max_desplazamiento as i32);
        self.desplazamiento = nuevo as u16;
    }

    fn dibujar(&mut self, frame: &mut Frame) {
        let area = frame.area();
        frame.render_widget(Block::new().bg(FONDO).fg(CREMA), area);
        let [cabecera, cuerpo, pie] =
            Layout::vertical([Constraint::Length(1), Constraint::Fill(1), Constraint::Length(1)])
                .areas(area);
        let [lateral, principal] =
            Layout::horizontal([Constraint::Length(28), Constraint::Fill(1)]).areas(cuerpo);

        dibujar_cabecera(frame, cabecera, self.libro());
        self.dibujar_libros(frame, lateral);
        self.dibujar_lectura(frame, principal);
        self.dibujar_pie(frame, pie);
    }

    fn borde(&self, panel: Panel) -> Block<'static> {
        let color = if self.foco == panel { ORO } else { TENUE };
        Block::bordered().border_type(BorderType::Rounded).border_style(Style::new().fg(color))
    }

    fn dibujar_libros(&self, frame: &mut Frame, area: Rect) {
        let testamento = if self.libro < PRIMER_LIBRO_NT { " Antiguo Testamento " } else { " Nuevo Testamento " };
        let items: Vec<ListItem> = libros()
            .iter()
            .map(|l| {
                ListItem::new(Line::from(vec![
                    Span::raw(format!("{:<18}", l.nombre)),
                    Span::styled(format!("{:>3}", l.capitulos.len()), Style::new().fg(TENUE)),
                ]))
            })
            .collect();
        let lista = List::new(items)
            .block(self.borde(Panel::Libros).title(Line::from(testamento.fg(ORO).bold()).centered()))
            .highlight_style(Style::new().bg(FONDO_SELECCION).fg(ORO).bold())
            .highlight_symbol("❯ ");
        let mut estado = ListState::default().with_selected(Some(self.libro));
        frame.render_stateful_widget(lista, area, &mut estado);
    }

    fn dibujar_lectura(&mut self, frame: &mut Frame, area: Rect) {
        let libro = self.libro();
        let versiculos = libro.capitulos[self.capitulo];
        let titulo = Line::from(vec![
            Span::raw(" "),
            libro.nombre.fg(ORO).bold(),
            " · ".fg(TENUE),
            format!("Capítulo {}", self.capitulo + 1).fg(CREMA),
            Span::raw(" "),
        ])
        .centered();
        let bloque = self.borde(Panel::Lectura).title(titulo).padding(Padding::new(2, 2, 1, 0));
        let interior = bloque.inner(area);
        frame.render_widget(bloque, area);

        let [zona_texto, zona_progreso] =
            Layout::vertical([Constraint::Fill(1), Constraint::Length(1)]).areas(interior);
        let [columna] = Layout::horizontal([Constraint::Max(ANCHO_LECTURA)])
            .flex(Flex::Center)
            .areas(zona_texto);

        let lineas: Vec<Line> = versiculos
            .iter()
            .enumerate()
            .map(|(i, texto)| {
                let cuerpo = if texto.is_empty() {
                    "(sin texto en esta edición)".fg(TENUE).italic()
                } else {
                    texto.fg(CREMA)
                };
                Line::from(vec![superindice(i + 1).fg(ORO), Span::raw(" "), cuerpo])
            })
            .collect();
        let parrafo = Paragraph::new(lineas).wrap(Wrap { trim: true });
        let total = parrafo.line_count(columna.width);
        self.max_desplazamiento = total.saturating_sub(columna.height as usize).min(u16::MAX as usize) as u16;
        self.desplazamiento = self.desplazamiento.min(self.max_desplazamiento);
        frame.render_widget(parrafo.scroll((self.desplazamiento, 0)), columna);

        if self.max_desplazamiento > 0 {
            let mut estado = ScrollbarState::new(self.max_desplazamiento as usize)
                .position(self.desplazamiento as usize);
            let barra = Scrollbar::new(ScrollbarOrientation::VerticalRight)
                .begin_symbol(None)
                .end_symbol(None)
                .thumb_style(Style::new().fg(ORO))
                .track_style(Style::new().fg(TENUE));
            frame.render_stateful_widget(barra, area.inner(Margin::new(0, 1)), &mut estado);
        }

        let capitulos = libro.capitulos.len();
        let progreso = LineGauge::default()
            .ratio((self.capitulo + 1) as f64 / capitulos as f64)
            .label(format!("{} de {} ", self.capitulo + 1, capitulos).fg(TENUE))
            .filled_style(Style::new().fg(ORO))
            .unfilled_style(Style::new().fg(TENUE));
        let [barra_progreso] = Layout::horizontal([Constraint::Max(ANCHO_LECTURA)])
            .flex(Flex::Center)
            .areas(zona_progreso);
        frame.render_widget(progreso, barra_progreso);
    }

    fn dibujar_pie(&self, frame: &mut Frame, area: Rect) {
        let mut partes: Vec<Span> = Vec::new();
        if self.numero.is_empty() {
            let atajos: &[(&str, &str)] = match self.foco {
                Panel::Libros => &[("↑↓", "elegir libro"), ("Enter", "leer")],
                Panel::Lectura => &[("↑↓", "desplazar"), ("Esc", "libros")],
            };
            for (tecla, accion) in atajos
                .iter()
                .chain(&[("←→", "capítulo"), ("1-9", "ir a capítulo"), ("Tab", "panel"), ("q", "salir")])
            {
                partes.push(format!(" {tecla} ").fg(FONDO).bg(ORO).bold());
                partes.push(format!(" {accion}  ").fg(TENUE));
            }
        } else {
            partes.push(" Ir al capítulo ".fg(FONDO).bg(ORO).bold());
            partes.push(format!(" {}▏", self.numero).fg(ORO).bold());
            partes.push(format!("  de {} · Enter para ir · Esc cancelar", self.libro().capitulos.len()).fg(TENUE));
        }
        frame.render_widget(Paragraph::new(Line::from(partes)).centered(), area);
    }
}

fn dibujar_cabecera(frame: &mut Frame, area: Rect, libro: &Libro) {
    frame.render_widget(
        Paragraph::new(Line::from(vec![" ✝  ".fg(ORO).bold(), "S A N T A   B I B L I A".fg(ORO).bold()])),
        area,
    );
    let edicion = if DEUTEROCANONICOS.contains(&libro.abrev) { "Biblia libre Latinoamericano " } else { "Reina-Valera 1909 " };
    frame.render_widget(Paragraph::new(edicion.fg(TENUE).italic()).right_aligned(), area);
}

/// 23 → "²³"
fn superindice(numero: usize) -> String {
    numero
        .to_string()
        .chars()
        .map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10).unwrap() as usize).unwrap())
        .collect()
}

fn ejecutar(terminal: &mut DefaultTerminal) -> std::io::Result<()> {
    let mut lector = Lector::nuevo();
    while !lector.salir {
        terminal.draw(|frame| lector.dibujar(frame))?;
        if let Event::Key(tecla) = event::read()?
            && tecla.kind == KeyEventKind::Press
        {
            if tecla.modifiers.contains(KeyModifiers::CONTROL) && tecla.code == KeyCode::Char('c') {
                break;
            }
            lector.tecla(tecla.code);
        }
    }
    Ok(())
}

fn main() -> std::io::Result<()> {
    ratatui::run(ejecutar)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ratatui::{Terminal, backend::TestBackend};

    fn indice(nombre: &str) -> usize {
        libros().iter().position(|l| l.nombre == nombre).unwrap()
    }

    fn teclas(lector: &mut Lector, codigos: &[KeyCode]) {
        for &c in codigos {
            lector.tecla(c);
        }
    }

    fn pantalla(lector: &mut Lector, ancho: u16, alto: u16) -> String {
        let mut terminal = Terminal::new(TestBackend::new(ancho, alto)).unwrap();
        terminal.draw(|f| lector.dibujar(f)).unwrap();
        let buffer = terminal.backend().buffer();
        buffer.content().chunks(ancho as usize).map(|fila| fila.iter().map(|c| c.symbol()).collect::<String>() + "\n").collect()
    }

    #[test]
    fn abre_en_genesis_1() {
        let mut lector = Lector::nuevo();
        let texto = pantalla(&mut lector, 120, 30);
        assert!(texto.contains("Génesis · Capítulo 1"));
        assert!(texto.contains("¹ EN el principio crió Dios"));
    }

    #[test]
    fn flecha_abajo_en_libros_cambia_de_libro_y_empieza_en_capitulo_1() {
        let mut lector = Lector::nuevo();
        teclas(&mut lector, &[KeyCode::Right, KeyCode::Down]);
        assert_eq!((lector.libro().nombre, lector.capitulo), ("Éxodo", 0));
    }

    #[test]
    fn capitulos_cruzan_de_un_libro_a_otro_sin_salirse_de_la_biblia() {
        let mut lector = Lector::nuevo();
        lector.tecla(KeyCode::Left);
        assert_eq!((lector.libro, lector.capitulo), (0, 0), "antes de Génesis 1 no hay nada");

        lector.elegir_libro(indice("Malaquías")); // 4 capítulos
        teclas(&mut lector, &[KeyCode::Right; 4]);
        assert_eq!((lector.libro().nombre, lector.capitulo), ("Mateo", 0));
        lector.tecla(KeyCode::Left);
        assert_eq!((lector.libro().nombre, lector.capitulo + 1), ("Malaquías", 4));

        lector.elegir_libro(libros().len() - 1);
        teclas(&mut lector, &[KeyCode::Right; 30]);
        assert_eq!((lector.libro().nombre, lector.capitulo + 1), ("Apocalipsis", 22));
    }

    #[test]
    fn escribir_numero_y_enter_va_al_capitulo() {
        let mut lector = Lector::nuevo();
        lector.elegir_libro(indice("Salmos"));
        teclas(&mut lector, &[KeyCode::Char('2'), KeyCode::Char('3'), KeyCode::Enter]);
        assert_eq!((lector.capitulo + 1, lector.foco), (23, Panel::Lectura));
        assert!(pantalla(&mut lector, 120, 30).contains("JEHOVÁ es mi pastor"));
    }

    #[test]
    fn capitulo_que_no_existe_no_mueve_nada() {
        let mut lector = Lector::nuevo();
        lector.elegir_libro(indice("Judas")); // 1 capítulo
        teclas(&mut lector, &[KeyCode::Char('9'), KeyCode::Enter]);
        assert_eq!(lector.capitulo, 0);
        assert!(lector.numero.is_empty());
    }

    #[test]
    fn desplazamiento_se_queda_dentro_del_texto() {
        let mut lector = Lector::nuevo();
        lector.elegir_libro(indice("Salmos"));
        teclas(&mut lector, &[KeyCode::Char('1'), KeyCode::Char('1'), KeyCode::Char('9'), KeyCode::Enter]);
        pantalla(&mut lector, 100, 20); // Salmo 119: no cabe, calcula el máximo
        assert!(lector.max_desplazamiento > 0);
        teclas(&mut lector, &[KeyCode::PageDown; 200]);
        assert_eq!(lector.desplazamiento, lector.max_desplazamiento);
        let final_ = pantalla(&mut lector, 100, 20);
        assert!(final_.contains("¹⁷⁶"), "el último versículo se ve al llegar al final");
        teclas(&mut lector, &[KeyCode::PageUp; 200]);
        assert_eq!(lector.desplazamiento, 0);
    }

    #[test]
    fn de_nehemias_pasa_a_tobias_y_la_cabecera_cambia_de_edicion() {
        let mut lector = Lector::nuevo();
        lector.elegir_libro(indice("Nehemías"));
        assert!(pantalla(&mut lector, 120, 30).contains("Reina-Valera 1909"));
        teclas(&mut lector, &[KeyCode::Right; 13]);
        assert_eq!((lector.libro().nombre, lector.capitulo), ("Tobías", 0));
        let texto = pantalla(&mut lector, 120, 30);
        assert!(texto.contains("Biblia libre Latinoamericano"));
        assert!(texto.contains("Antiguo Testamento"));
    }

    #[test]
    fn q_sale() {
        let mut lector = Lector::nuevo();
        lector.tecla(KeyCode::Char('q'));
        assert!(lector.salir);
    }
}
