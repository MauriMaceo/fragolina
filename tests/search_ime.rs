//MAYUSCULAS// PRUEBA DEL TECLADO DE ANDROID: LO QUE EL USUARIO COMPONE YA FILTRA EL CATÁLOGO //

use fragolina::{MainWindow, ui};
use slint::{ComponentHandle, Model, SharedString};

//MAYUSCULAS// BASE DE DATOS TEMPORAL ÚNICA POR PROCESO DE PRUEBA //
fn database_path() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("fragolina-ime-{}.db", std::process::id()))
}

//MAYUSCULAS// ENVÍA UN EVENTO DEL BACKEND, COMO HACE ANDROID //
fn dispatch(ui: &MainWindow, event: i_slint_core::platform::WindowEvent) {
    let adapter = i_slint_core::window::WindowInner::from_pub(ui.window()).window_adapter();
    adapter.window().dispatch_event(event);
}

//MAYUSCULAS// REPLICA LO QUE MANDA EL TECLADO MIENTRAS COMPONE UNA PALABRA //
fn compose(ui: &MainWindow, word: &str) {
    use i_slint_core::input::{InternalKeyEvent, KeyEvent, KeyEventType};

    let internal = InternalKeyEvent {
        event_type: KeyEventType::UpdateComposition,
        preedit_text: SharedString::from(word),
        preedit_selection: Some(0..word.len() as i32),
        replacement_range: Some(i32::MIN..i32::MAX),
        cursor_position: Some(0),
        anchor_position: Some(0),
        key_event: KeyEvent::default(),
    };

    dispatch(ui, i_slint_core::platform::WindowEvent::internal(internal));
}

//MAYUSCULAS// CONFIRMA LA PALABRA, COMO CUANDO EL USUARIO PULSA ESPACIO //
fn commit(ui: &MainWindow, word: &str) {
    use i_slint_core::input::{InternalKeyEvent, KeyEvent, KeyEventType};

    let mut key_event = KeyEvent::default();
    key_event.text = SharedString::from(word);

    let internal = InternalKeyEvent {
        event_type: KeyEventType::CommitComposition,
        replacement_range: Some(i32::MIN..i32::MAX),
        cursor_position: Some(word.len() as i32),
        anchor_position: Some(word.len() as i32),
        key_event,
        ..Default::default()
    };

    dispatch(ui, i_slint_core::platform::WindowEvent::internal(internal));
}

#[test]
fn la_composicion_del_teclado_filtra_el_catalogo() {
    i_slint_backend_testing::init_integration_test_with_mock_time();

    let path = database_path();
    let _ = std::fs::remove_file(&path);

    let ui = MainWindow::new().expect("ventana principal");
    ui::bridge::setup(&ui, &path);

    ui.invoke_open_food_search(0);
    assert!(ui.get_search_open(), "el buscador debe abrirse");

    let listed = ui.get_search_results().row_count();
    assert_eq!(listed, 60, "la lista debe llegar al tope de filas");

    //MAYUSCULAS// DEJA PASAR EL REINTENTO DE FOCO DEL DIÁLOGO ANTES DE ESCRIBIR //
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(700));

    //MAYUSCULAS// EL TECLADO DEJA LA PALABRA COMPUESTA SIN CONFIRMAR: NO LLEGA EDITED //
    compose(&ui, "pollo");

    //MAYUSCULAS// EL DIÁLOGO COMPRUEBA EL TEXTO EFECTIVO CADA 250 MS //
    i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(600));

    let results = ui.get_search_results();
    assert!(
        results.row_count() > 0 && results.row_count() < listed,
        "la composición debe filtrar el catálogo: {} de {listed}",
        results.row_count()
    );

    let first = results.row_data(0).expect("primer resultado");
    assert!(
        fragolina::data::catalog::normalize(first.name.as_str()).contains("pollo"),
        "el primer resultado no coincide: {}",
        first.name
    );

    //MAYUSCULAS// AL CONFIRMAR, EL TECLADO ENTREGA LA PALABRA AL CAMPO //
    commit(&ui, "pollo ");
    assert_eq!(ui.get_search_text().as_str(), "pollo ");

    let _ = std::fs::remove_file(&path);
}
