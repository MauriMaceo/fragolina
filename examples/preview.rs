//MAYUSCULAS// RENDERIZADOR HEADLESS DE LA UI PARA REVISARLA SIN EMULADOR //
// USO: cargo run --example preview -- <pantalla> <ancho> <alto> <salida.ppm> [--demo] //

use std::path::PathBuf;
use std::rc::Rc;

use slint::ComponentHandle;
use slint::Model;
use slint::SharedString;
use slint::platform::software_renderer::{
    MinimalSoftwareWindow, PremultipliedRgbaColor, RepaintBufferType,
};
use slint::platform::{Platform, WindowAdapter};

struct PreviewPlatform {
    window: Rc<MinimalSoftwareWindow>,
}

impl Platform for PreviewPlatform {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        Ok(self.window.clone())
    }
}

//MAYUSCULAS// FILAS DE EJEMPLO PARA VER LAS CARDS CON CONTENIDO REAL //
fn seed_demo(path: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    let connection = fragolina::data::db::open(path)?;
    let today = fragolina::domain::date::today_iso();
    let rows: [(&str, i64, f64, f64, f64, f64, f64); 7] = [
        ("Avena con leche", 0, 240.0, 180.0, 7.0, 30.0, 4.0),
        ("Plátano", 0, 118.0, 105.0, 1.3, 27.0, 0.3),
        ("Pechuga de pollo", 1, 165.0, 248.0, 46.0, 0.0, 5.4),
        ("Arroz blanco", 1, 150.0, 195.0, 4.0, 42.0, 0.4),
        ("Aguacate", 1, 50.0, 80.0, 1.0, 4.0, 7.3),
        ("Yogur griego", 2, 150.0, 145.0, 15.0, 6.0, 7.0),
        ("Almendras", 2, 30.0, 173.0, 6.3, 6.0, 15.0),
    ];
    for (name, meal, grams, kcal, protein, carbs, fat) in rows {
        connection.execute(
            "INSERT INTO meal_entries
             (date, meal_index, name, grams, calories, protein, carbs, fat, sodium, fiber)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, 0)",
            rusqlite::params![today, meal, name, grams, kcal, protein, carbs, fat],
        )?;
    }
    //MAYUSCULAS// RETROCEDE LA INSTALACIÓN Y SIEMBRA DÍAS PASADOS PARA VER EL CALENDARIO //
    let install = fragolina::domain::date::add_days(&today, -6);
    connection.execute(
        "INSERT OR IGNORE INTO app_state
             (id, current_date, meal_count, meal_names, detached_names, install_date)
         VALUES (1, ?1, 3, '[\"Comida 1\",\"Comida 2\",\"Comida 3\"]', '[]', ?2)",
        rusqlite::params![today, install],
    )?;
    connection.execute(
        "UPDATE app_state SET install_date = ?1",
        rusqlite::params![install],
    )?;

    //MAYUSCULAS// DÍA RELATIVO, COMIDA, NOMBRE Y MACROS DE LA ENTRADA DE EJEMPLO //
    type PastRow = (&'static str, i64, &'static str, f64, f64, f64, f64, f64);
    let past: [PastRow; 3] = [
        ("-1", 0, "Avena con leche", 240.0, 180.0, 7.0, 30.0, 4.0),
        ("-1", 1, "Tacos al pastor", 200.0, 420.0, 22.0, 40.0, 18.0),
        ("-3", 0, "Chilaquiles", 250.0, 380.0, 12.0, 30.0, 22.0),
    ];
    for (delta, meal, name, grams, kcal, protein, carbs, fat) in past {
        let date = fragolina::domain::date::add_days(&today, delta.parse()?);
        connection.execute(
            "INSERT INTO meal_entries
             (date, meal_index, name, grams, calories, protein, carbs, fat, sodium, fiber)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, 0)",
            rusqlite::params![date, meal, name, grams, kcal, protein, carbs, fat],
        )?;
    }

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let screen = args.next().unwrap_or_else(|| "main".into());
    let width: u32 = args.next().and_then(|v| v.parse().ok()).unwrap_or(412);
    let height: u32 = args.next().and_then(|v| v.parse().ok()).unwrap_or(892);
    let output = args.next().unwrap_or_else(|| "preview.ppm".into());
    let demo = std::env::args().any(|arg| arg == "--demo");

    let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(PreviewPlatform {
        window: window.clone(),
    }))?;

    let ui = fragolina::MainWindow::new()?;

    let database: PathBuf = std::env::temp_dir().join("fragolina-preview.db");
    if demo {
        let _ = std::fs::remove_file(&database);
        seed_demo(&database)?;
    }
    fragolina::ui::bridge::setup(&ui, &database);

    //MAYUSCULAS// ELIGE LA CAPA A CAPTURAR //
    match screen.as_str() {
        "splash" => {
            ui.set_splash_visible(true);
            ui.set_splash_hidden(false);
        }
        "main" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
        }
        "meal" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            ui.set_open_meal_index(0);
            ui.set_meal_open(true);
        }
        "search" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            ui.invoke_open_food_search(0);

            //MAYUSCULAS// PREVIEW_PICK=TEXTO ABRE LA FICHA DE UN ALIMENTO CONCRETO //
            if let Ok(text) = std::env::var("PREVIEW_PICK") {
                ui.invoke_search_foods(SharedString::from(text.as_str()), 0);
                let results = ui.get_search_results();
                if let Some(row) = results.row_data(0) {
                    ui.invoke_select_food(row.id);
                }
            }
        }
        "form" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            //MAYUSCULAS// BORRADOR DE EJEMPLO PARA VER EL DIÁLOGO DE PORCIÓN //
            ui.set_food_form_draft(fragolina::FoodDraft {
                name: SharedString::from("Avena con leche"),
                grams: 60.0,
                calories: 220.0,
                protein: 8.0,
                carbs: 34.0,
                fat: 5.0,
                sodium: 90.0,
                fiber: 4.0,
            });
            ui.set_food_form_open(true);
        }
        "delete" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            ui.set_delete_name(SharedString::from("Avena con leche"));
            ui.set_delete_open(true);
        }
        "catalog-delete" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            ui.set_catalog_delete_name(SharedString::from("Avena con leche"));
            ui.set_catalog_delete_open(true);
        }
        "summary" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            let yesterday =
                fragolina::domain::date::add_days(&fragolina::domain::date::today_iso(), -1);
            ui.invoke_open_calendar();
            ui.invoke_open_day_summary(SharedString::from(yesterday));
        }
        "calendar" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            //MAYUSCULAS// SE INVOCA EL CALLBACK PARA QUE RUST PUBLIQUE LOS DÍAS //
            ui.invoke_open_calendar();
        }
        "sources" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            ui.invoke_open_data_sources();
        }
        "settings" => {
            ui.set_splash_visible(false);
            ui.set_splash_hidden(true);
            ui.set_settings_hidden(false);
            ui.set_settings_open(true);
        }
        other => return Err(format!("pantalla desconocida: {other}").into()),
    }

    ui.show()?;
    window.set_size(slint::PhysicalSize::new(width, height));
    //MAYUSCULAS// DEJA CORRER UN CICLO DE TIMERS Y ANIMACIONES ANTES DE CAPTURAR //
    slint::platform::update_timers_and_animations();

    let mut buffer = vec![
        PremultipliedRgbaColor {
            red: 0,
            green: 0,
            blue: 0,
            alpha: 255,
        };
        (width * height) as usize
    ];
    window.draw_if_needed(|renderer| {
        renderer.render(&mut buffer, width as usize);
    });

    //MAYUSCULAS// ESCRIBE UN PPM SIN DEPENDENCIAS; LUEGO SE CONVIERTE A PNG //
    let mut ppm = Vec::with_capacity(buffer.len() * 3);
    ppm.extend_from_slice(format!("P6\n{width} {height}\n255\n").as_bytes());
    for pixel in &buffer {
        ppm.extend_from_slice(&[pixel.red, pixel.green, pixel.blue]);
    }
    std::fs::write(&output, ppm)?;
    println!("captura escrita en {output} ({width}x{height})");
    Ok(())
}
