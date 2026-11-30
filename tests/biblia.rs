use biblia_rs::{libro, libros};

#[test]
fn tiene_73_libros_y_35208_versiculos() {
    assert_eq!(libros().len(), 73);
    let total: usize = libros().iter().flat_map(|l| l.capitulos).map(|c| c.len()).sum();
    assert_eq!(total, 35208); // 31 102 de la RV1909 + 4106 deuterocanónicos
}

#[test]
fn empieza_en_genesis_y_termina_en_apocalipsis() {
    assert_eq!(libros()[0].versiculo(1, 1), Some("EN el principio crió Dios los cielos y la tierra."));
    let apocalipsis = libros().last().unwrap();
    assert_eq!(apocalipsis.nombre, "Apocalipsis");
    assert_eq!(
        apocalipsis.versiculo(22, 21),
        Some("La gracia de nuestro Señor Jesucristo sea con todos vosotros. Amén.")
    );
}

#[test]
fn busca_libro_por_nombre_o_abreviatura_sin_importar_mayusculas() {
    for nombre in ["Juan", "juan", "JOH", " joh "] {
        assert_eq!(libro(nombre).map(|l| l.nombre), Some("Juan"), "falló con {nombre:?}");
    }
    assert_eq!(libro("1 juan").map(|l| l.abrev), Some("1JO"));
    assert!(libro("Hechizos").is_none());
}

#[test]
fn cantidad_de_capitulos_conocida() {
    assert_eq!(libro("Salmos").unwrap().capitulos.len(), 150);
    assert_eq!(libro("Génesis").unwrap().capitulos.len(), 50);
    assert_eq!(libro("Judas").unwrap().capitulos.len(), 1);
}

#[test]
fn referencias_que_no_existen_devuelven_none() {
    let juan = libro("Juan").unwrap();
    assert_eq!(juan.versiculo(0, 1), None);
    assert_eq!(juan.versiculo(3, 0), None);
    assert_eq!(juan.versiculo(22, 1), None);
    assert_eq!(juan.versiculo(3, 99), None);
}

#[test]
fn versiculos_vacios_de_la_fuente_se_conservan() {
    assert_eq!(libro("Números").unwrap().versiculo(12, 16), Some(""));
    assert_eq!(libro("1 Samuel").unwrap().versiculo(23, 29), Some(""));
}

#[test]
fn orden_catolico_con_los_deuterocanonicos_en_su_sitio() {
    let nombres: Vec<&str> = libros().iter().map(|l| l.nombre).collect();
    let despues_de = |a: &str| nombres[nombres.iter().position(|n| *n == a).unwrap() + 1];
    assert_eq!(despues_de("Nehemías"), "Tobías");
    assert_eq!(despues_de("Tobías"), "Judit");
    assert_eq!(despues_de("Judit"), "Ester");
    assert_eq!(despues_de("Ester"), "1 Macabeos");
    assert_eq!(despues_de("2 Macabeos"), "Job");
    assert_eq!(despues_de("Cantares"), "Sabiduría");
    assert_eq!(despues_de("Sabiduría"), "Eclesiástico");
    assert_eq!(despues_de("Eclesiástico"), "Isaías");
    assert_eq!(despues_de("Lamentaciones"), "Baruc");
    assert_eq!(despues_de("Baruc"), "Ezequiel");
    assert_eq!(despues_de("Malaquías"), "Mateo");
}

#[test]
fn deuterocanonicos_tienen_su_texto() {
    assert_eq!(libro("Sabiduría").unwrap().versiculo(3, 1).map(|v| v.starts_with("Pero las almas de los justos")), Some(true));
    assert_eq!(libro("TOB").unwrap().capitulos.len(), 14);
    assert_eq!(libro("2 macabeos").unwrap().capitulos.len(), 15);
    // Baruc 6 es la Carta de Jeremías, como en las Biblias católicas.
    assert!(libro("Baruc").unwrap().versiculo(6, 1).unwrap().starts_with("Copia de la carta que Jeremías"));
    // Eclesiástico salta números que el griego no tiene: quedan vacíos para no correr la numeración.
    let sir = libro("Eclesiástico").unwrap();
    assert_eq!(sir.versiculo(26, 20), Some(""));
    assert!(!sir.versiculo(26, 28).unwrap().is_empty());
}
