slint::include_modules!();

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: slint::android::AndroidApp) {
    slint::android::init(app).expect("Error inicializando Slint para Android");

    let main_window = MainWindow::new().expect("Error creando la ventana");
    main_window.run().expect("Error ejecutando la ventana");
}
