//MAYUSCULAS// ENTRY POINT MÍNIMO: ARRANQUE DE ANDROID Y ENLACE CON LA UI //

pub mod data;
pub mod domain;
pub mod ui;

slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    //MAYUSCULAS// CALCULA LA RUTA DE LA BASE DE DATOS ANTES DE CEDER EL HANDLE A SLINT //
    let database_path = app
        .internal_data_path()
        .map(|path| path.join("fragolina.db"));

    //MAYUSCULAS// INICIALIZA EL BACKEND ANDROID DE SLINT SIN PANICAR //
    if let Err(error) = slint::android::init(app) {
        eprintln!("Error inicializando Slint para Android: {error}");
        return;
    }

    let Some(database_path) = database_path else {
        eprintln!("Error: Android no expone el directorio de datos internos");
        return;
    };

    //MAYUSCULAS// CREA LA VENTANA, CONECTA EL ESTADO Y LA EJECUTA REPORTANDO FALLOS //
    match MainWindow::new() {
        Ok(main_window) => {
            ui::bridge::setup(&main_window, &database_path);
            if let Err(error) = main_window.run() {
                eprintln!("Error ejecutando la ventana principal: {error}");
            }
        }
        Err(error) => eprintln!("Error creando la ventana principal: {error}"),
    }
}
