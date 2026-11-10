//MAYUSCULAS// PUENTE ENTRE LA UI DE SLINT Y EL ESTADO DE DOMINIO //

use std::cell::RefCell;
use std::rc::Rc;

use slint::{Model, ModelRc, SharedString, VecModel};

use crate::MainWindow;
use crate::domain::state::AppState;

//MAYUSCULAS// CONECTA EL ESTADO EN MEMORIA CON LAS PROPIEDADES Y CALLBACKS DE LA VENTANA //
pub fn setup(window: &MainWindow) {
    let state = Rc::new(RefCell::new(AppState::new()));

    //MAYUSCULAS// MODELO COMPARTIDO: SLINT EDITA LAS FILAS Y RUST LAS LEE AL GUARDAR //
    let names = Rc::new(VecModel::from(to_shared(state.borrow().meal_names())));

    window.set_meal_count(state.borrow().meal_count());
    window.set_meal_names(ModelRc::from(names.clone()));

    //MAYUSCULAS// AL ELEGIR OTRO NÚMERO DE COMIDAS SE RECALCULAN LOS NOMBRES //
    {
        let state = Rc::clone(&state);
        let names = Rc::clone(&names);
        window.on_resize_meals(move |count| {
            let mut app = match state.try_borrow_mut() {
                Ok(app) => app,
                Err(_) => return,
            };
            app.resize_meals(count);
            names.set_vec(to_shared(app.meal_names()));
        });
    }

    //MAYUSCULAS// AL GUARDAR SE LLEVAN AL ESTADO LOS NOMBRES ESCRITOS EN LA UI //
    {
        let state = Rc::clone(&state);
        let names = Rc::clone(&names);
        window.on_save_settings(move || {
            let edited = read_names(&names);
            let mut app = match state.try_borrow_mut() {
                Ok(app) => app,
                Err(_) => return,
            };
            app.set_meal_names(edited);
        });
    }
}

//MAYUSCULAS// CONVIERTE LOS NOMBRES DEL DOMINIO AL TIPO DE TEXTO DE SLINT //
fn to_shared(names: &[String]) -> Vec<SharedString> {
    names
        .iter()
        .map(|name| SharedString::from(name.as_str()))
        .collect()
}

//MAYUSCULAS// LEE LAS FILAS DEL MODELO SIN DAR POR HECHO QUE TODAS EXISTEN //
fn read_names(names: &VecModel<SharedString>) -> Vec<String> {
    (0..names.row_count())
        .filter_map(|row| names.row_data(row))
        .map(|name| name.to_string())
        .collect()
}
