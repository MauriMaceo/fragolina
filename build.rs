fn main() {
    //MAYUSCULAS// COMPILA LA UI DE SLINT Y ABORTA EL BUILD SI HAY ERRORES //
    if let Err(error) = slint_build::compile("ui/main.slint") {
        eprintln!("Error compilando la UI de Slint: {error}");
        std::process::exit(1);
    }
}
