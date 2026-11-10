//MAYUSCULAS// ESTADO EN MEMORIA DEL DÍA: NÚMERO DE COMIDAS Y SUS NOMBRES //

//MAYUSCULAS// LÍMITES DE COMIDAS POR DÍA QUE LA UI PERMITE ELEGIR //
pub const MIN_MEALS: i32 = 1;
pub const MAX_MEALS: i32 = 7;

//MAYUSCULAS// NÚMERO DE COMIDAS CON EL QUE ARRANCA LA APLICACIÓN //
pub const DEFAULT_MEAL_COUNT: i32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppState {
    meal_count: i32,
    meal_names: Vec<String>,
    //MAYUSCULAS// NOMBRES RECORTADOS AL REDUCIR COMIDAS, PARA RECUPERARLOS SI SE VUELVE A SUBIR //
    detached_names: Vec<String>,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new()
    }
}

impl AppState {
    //MAYUSCULAS// ESTADO INICIAL: TRES COMIDAS NOMBRADAS "COMIDA 1" A "COMIDA 3" //
    pub fn new() -> Self {
        Self {
            meal_count: DEFAULT_MEAL_COUNT,
            meal_names: (1..=DEFAULT_MEAL_COUNT as usize)
                .map(default_name_for_position)
                .collect(),
            detached_names: Vec::new(),
        }
    }

    pub fn meal_count(&self) -> i32 {
        self.meal_count
    }

    pub fn meal_names(&self) -> &[String] {
        &self.meal_names
    }

    //MAYUSCULAS// COPIA LOS NOMBRES EDITADOS EN LA UI RESPETANDO EL NÚMERO ACTUAL //
    pub fn set_meal_names(&mut self, names: Vec<String>) {
        self.meal_names = names.into_iter().take(self.meal_count as usize).collect();

        //MAYUSCULAS// SI LA UI DEVOLVIERA MENOS NOMBRES, SE COMPLETAN LOS QUE FALTAN //
        while self.meal_names.len() < self.meal_count as usize {
            let position = self.meal_names.len() + 1;
            self.meal_names.push(default_name_for_position(position));
        }
    }

    //MAYUSCULAS// AJUSTA EL NÚMERO DE COMIDAS CONSERVANDO LOS NOMBRES YA DEFINIDOS //
    pub fn resize_meals(&mut self, count: i32) {
        let target = count.clamp(MIN_MEALS, MAX_MEALS);
        if target == self.meal_count {
            return;
        }

        if target < self.meal_count {
            //MAYUSCULAS// GUARDA LOS NOMBRES SOBRANTES ANTES DE RECORTAR //
            self.detached_names = self.meal_names.split_off(target as usize);
        } else {
            let missing = target as usize - self.meal_names.len();
            for _ in 0..missing {
                let name = if self.detached_names.is_empty() {
                    default_name_for_position(self.meal_names.len() + 1)
                } else {
                    //MAYUSCULAS// RECUPERA EN ORDEN LOS NOMBRES QUE SE HABÍAN RECORTADO //
                    self.detached_names.remove(0)
                };
                self.meal_names.push(name);
            }
        }

        self.meal_count = target;
    }
}

//MAYUSCULAS// NOMBRE POR DEFECTO DE UNA COMIDA: "COMIDA N" SEGÚN SU POSICIÓN //
fn default_name_for_position(position: usize) -> String {
    format!("Comida {position}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_inicial_tiene_tres_comidas_por_defecto() {
        let state = AppState::new();
        assert_eq!(state.meal_count(), 3);
        assert_eq!(state.meal_names(), ["Comida 1", "Comida 2", "Comida 3"]);
    }

    #[test]
    fn crecer_hasta_cinco_numera_las_comidas_nuevas() {
        let mut state = AppState::new();
        state.resize_meals(5);
        assert_eq!(
            state.meal_names(),
            ["Comida 1", "Comida 2", "Comida 3", "Comida 4", "Comida 5"]
        );
    }

    #[test]
    fn reducir_y_volver_a_crecer_recupera_los_nombres_editados() {
        let mut state = AppState::new();
        state.resize_meals(5);
        state.set_meal_names(vec![
            "Comida 1".to_string(),
            "Comida 2".to_string(),
            "Comida 3".to_string(),
            "Merienda".to_string(),
            "Recena".to_string(),
        ]);

        state.resize_meals(3);
        assert_eq!(state.meal_count(), 3);
        assert_eq!(state.meal_names(), ["Comida 1", "Comida 2", "Comida 3"]);

        state.resize_meals(5);
        assert_eq!(state.meal_names()[3], "Merienda");
        assert_eq!(state.meal_names()[4], "Recena");
    }

    #[test]
    fn el_numero_de_comidas_se_limita_al_rango_permitido() {
        let mut state = AppState::new();

        state.resize_meals(0);
        assert_eq!(state.meal_count(), MIN_MEALS);
        assert_eq!(state.meal_names().len(), 1);

        state.resize_meals(99);
        assert_eq!(state.meal_count(), MAX_MEALS);
        assert_eq!(state.meal_names().len(), MAX_MEALS as usize);
        assert_eq!(state.meal_names()[MAX_MEALS as usize - 1], "Comida 7");
    }

    #[test]
    fn set_meal_names_completa_si_llegan_menos_nombres() {
        let mut state = AppState::new();
        state.set_meal_names(vec!["Almuerzo".to_string()]);
        assert_eq!(state.meal_names(), ["Almuerzo", "Comida 2", "Comida 3"]);
    }
}
