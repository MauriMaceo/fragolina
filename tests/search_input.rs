//MAYUSCULAS// PRUEBA DE EXTREMO A EXTREMO: ESCRIBIR EN EL BUSCADOR Y FILTRAR EL CATÁLOGO //

use fragolina::{MainWindow, ui};
use slint::{ComponentHandle, Model, SharedString};

//MAYUSCULAS// BASE DE DATOS TEMPORAL ÚNICA POR PROCESO DE PRUEBA //
fn database_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("fragolina-busqueda-{}.db", std::process::id()))
}

//MAYUSCULAS// SIMULA TECLAS FÍSICAS SOBRE EL CAMPO QUE TIENE EL FOCO //
fn type_text(ui: &MainWindow, text: &str) {
    use i_slint_core::platform::WindowEvent;

    let adapter = i_slint_core::window::WindowInner::from_pub(ui.window()).window_adapter();
    for character in text.chars() {
        let text = SharedString::from(character);
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        adapter
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text });
    }
}

#[test]
fn escribir_en_el_buscador_filtra_los_alimentos() {
    i_slint_backend_testing::init_no_event_loop();

    let path = database_path();
    let _ = std::fs::remove_file(&path);

    let ui = MainWindow::new().expect("ventana principal");
    ui::bridge::setup(&ui, &path);

    ui.invoke_open_food_search(0);
    assert!(ui.get_search_open(), "el buscador debe abrirse");

    //MAYUSCULAS// LA LISTA SE RECORTA PARA QUE EL PRIMER TECLAZO NO PESE //
    let listed = ui.get_search_results().row_count();
    let total = ui.get_search_total();
    assert!(
        total as usize > listed,
        "el catálogo debe tener más de {listed} alimentos"
    );
    assert_eq!(listed, 60, "la lista debe llegar al tope de filas");

    //MAYUSCULAS// EL FOCO SE PIDE AL ABRIR, ASÍ QUE LA SECUENCIA DE TECLAS LLEGA AL CAMPO //
    type_text(&ui, "pollo");

    assert_eq!(
        ui.get_search_text().as_str(),
        "pollo",
        "el texto escrito debe quedar en el campo de búsqueda"
    );

    //MAYUSCULAS// LA CONSULTA SE LANZA AL DEJAR DE ESCRIBIR; AQUÍ SE INVOCA DIRECTA //
    ui.invoke_search_foods(SharedString::from("pollo"), 0);

    let results = ui.get_search_results();
    assert!(
        results.row_count() > 0 && results.row_count() < listed,
        "la búsqueda debe filtrar el catálogo: {} de {listed}",
        results.row_count()
    );
    assert_eq!(ui.get_search_total(), results.row_count() as i32);

    let first = results.row_data(0).expect("primer resultado");
    assert!(
        fragolina::data::catalog::normalize(first.name.as_str()).contains("pollo"),
        "el primer resultado no coincide: {}",
        first.name
    );

    //MAYUSCULAS// ELEGIR Y AÑADIR EL ALIMENTO CIERRA EL BUSCADOR Y LO GUARDA EN LA COMIDA //
    ui.invoke_select_food(first.id);
    let amount = ui.get_search_amount();
    ui.invoke_add_catalog_food(first.id, amount, 1.0);

    assert!(!ui.get_search_open(), "el buscador debe cerrarse al añadir");
    let meals = ui.get_meals();
    let entries = meals.row_data(0).expect("comida 1").entries;
    assert!(
        entries.iter().any(|entry| entry.name == first.name),
        "el alimento añadido no aparece en la comida"
    );

    let _ = std::fs::remove_file(&path);
}
