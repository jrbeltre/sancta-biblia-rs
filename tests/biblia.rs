use biblia_rs::{libro, libros};

#[test]
fn tiene_66_libros_y_31102_versiculos() {
    assert_eq!(libros().len(), 66);
    let total: usize = libros().iter().flat_map(|l| l.capitulos).map(|c| c.len()).sum();
    assert_eq!(total, 31102);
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
