slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    //MAYUSCULAS// INICIALIZA EL BACKEND ANDROID DE SLINT SIN PANICAR //
    if let Err(error) = slint::android::init(app) {
        eprintln!("Error inicializando Slint para Android: {error}");
        return;
    }

    //MAYUSCULAS// CREA LA VENTANA PRINCIPAL Y LA EJECUTA REPORTANDO FALLOS //
    match MainWindow::new() {
        Ok(main_window) => {
            if let Err(error) = main_window.run() {
                eprintln!("Error ejecutando la ventana principal: {error}");
            }
        }
        Err(error) => eprintln!("Error creando la ventana principal: {error}"),
    }
}
