//MAYUSCULAS// ESTADO EN MEMORIA DEL DÍA: COMIDAS, NOMBRES Y ENTRADAS //

use super::date;
use super::feedback;
use super::models::{DailyFeedback, FeedbackLevel, FoodEntry, MealTotals, MealView};
use super::targets::{self, Targets};

//MAYUSCULAS// LÍMITES DE COMIDAS POR DÍA QUE LA UI PERMITE ELEGIR //
pub const MIN_MEALS: i32 = 1;
pub const MAX_MEALS: i32 = 7;

//MAYUSCULAS// NÚMERO DE COMIDAS CON EL QUE ARRANCA LA APLICACIÓN //
pub const DEFAULT_MEAL_COUNT: i32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct AppState {
    current_date: String,
    meal_count: i32,
    //MAYUSCULAS// METAS DIARIAS CALCULADAS DESDE EL PERFIL DEL USUARIO //
    targets: Targets,
    meal_names: Vec<String>,
    //MAYUSCULAS// NOMBRES RECORTADOS AL REDUCIR COMIDAS, PARA RECUPERARLOS SI SE VUELVE A SUBIR //
    detached_names: Vec<String>,
    //MAYUSCULAS// TODAS LAS ENTRADAS DEL DÍA, IDENTIFICADAS POR SU MEAL_INDEX //
    entries: Vec<FoodEntry>,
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
            current_date: date::today_iso(),
            meal_count: DEFAULT_MEAL_COUNT,
            targets: targets::default_targets(),
            meal_names: (1..=DEFAULT_MEAL_COUNT as usize)
                .map(default_name_for_position)
                .collect(),
            detached_names: Vec::new(),
            entries: Vec::new(),
        }
    }

    pub fn current_date(&self) -> &str {
        &self.current_date
    }

    //MAYUSCULAS// RECONSTRUYE EL ESTADO TAL COMO SE GUARDÓ EN SQLITE //
    pub fn from_parts(
        current_date: String,
        meal_count: i32,
        meal_names: Vec<String>,
        detached_names: Vec<String>,
        entries: Vec<FoodEntry>,
    ) -> Self {
        let mut state = Self {
            current_date,
            meal_count: meal_count.clamp(MIN_MEALS, MAX_MEALS),
            targets: targets::default_targets(),
            meal_names,
            detached_names,
            entries,
        };

        //MAYUSCULAS// NORMALIZA LA LISTA DE NOMBRES AL NÚMERO DE COMIDAS GUARDADO //
        state.meal_names.truncate(state.meal_count as usize);
        while state.meal_names.len() < state.meal_count as usize {
            let position = state.meal_names.len() + 1;
            state.meal_names.push(default_name_for_position(position));
        }

        state
    }

    pub fn meal_count(&self) -> i32 {
        self.meal_count
    }

    //MAYUSCULAS// METAS DIARIAS VIGENTES PARA LAS BARRAS Y EL FEEDBACK //
    pub fn targets(&self) -> Targets {
        self.targets
    }

    pub fn set_targets(&mut self, targets: Targets) {
        self.targets = targets;
    }

    pub fn meal_names(&self) -> &[String] {
        &self.meal_names
    }

    pub fn detached_names(&self) -> &[String] {
        &self.detached_names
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

    pub fn entries(&self) -> &[FoodEntry] {
        &self.entries
    }

    //MAYUSCULAS// SUSTITUYE TODAS LAS ENTRADAS; SE USA AL CARGAR DESDE SQLITE //
    pub fn set_entries(&mut self, entries: Vec<FoodEntry>) {
        self.entries = entries;
    }

    //MAYUSCULAS// AÑADE UNA ENTRADA YA PERSISTIDA CON SU ID DE SQLITE //
    pub fn add_entry(&mut self, entry: FoodEntry) {
        self.entries.push(entry);
    }

    //MAYUSCULAS// ACTUALIZA UNA ENTRADA EXISTENTE BUSCÁNDOLA POR ID //
    pub fn replace_entry(&mut self, entry: FoodEntry) {
        if let Some(existing) = self
            .entries
            .iter_mut()
            .find(|current| current.id == entry.id)
        {
            *existing = entry;
        }
    }

    //MAYUSCULAS// ELIMINA UNA ENTRADA POR ID SIN FALLAR SI YA NO EXISTE //
    pub fn remove_entry(&mut self, id: i64) {
        self.entries.retain(|entry| entry.id != id);
    }

    //MAYUSCULAS// TOTALES DE UNA COMIDA CONCRETA //
    pub fn meal_totals(&self, meal_index: i32) -> MealTotals {
        MealTotals::from_entries(
            self.entries
                .iter()
                .filter(|entry| entry.meal_index == meal_index),
        )
    }

    //MAYUSCULAS// TOTALES DEL DÍA: SOLO LAS COMIDAS ACTIVAS, NO LAS OCULTAS AL REDUCIR //
    pub fn day_totals(&self) -> MealTotals {
        MealTotals::from_entries(
            self.entries
                .iter()
                .filter(|entry| entry.meal_index >= 0 && entry.meal_index < self.meal_count),
        )
    }

    //MAYUSCULAS// VISTAS DE TODAS LAS COMIDAS CON SUS TOTALES Y SU FEEDBACK //
    pub fn meals(&self) -> Vec<MealView> {
        (0..self.meal_count)
            .map(|index| {
                let meal_entries: Vec<&FoodEntry> = self
                    .entries
                    .iter()
                    .filter(|entry| entry.meal_index == index)
                    .collect();
                let totals = MealTotals::from_entries(meal_entries.iter().copied());

                //MAYUSCULAS// UNA COMIDA VACÍA NO SE EVALÚA PARA NO GENERAR RUIDO //
                let (messages, overall) = if meal_entries.is_empty() {
                    (Vec::new(), FeedbackLevel::Neutral)
                } else {
                    let feedback = feedback::evaluate_meal(index, &totals, &self.targets);
                    (feedback.messages, feedback.overall)
                };

                MealView {
                    index,
                    name: self
                        .meal_names
                        .get(index as usize)
                        .cloned()
                        .unwrap_or_else(|| default_name_for_position(index as usize + 1)),
                    entry_count: meal_entries.len() as i32,
                    totals,
                    messages,
                    overall,
                }
            })
            .collect()
    }

    //MAYUSCULAS// FEEDBACK DEL DÍA; SIN ENTRADAS NO SE EVALÚA NADA //
    pub fn daily(&self) -> DailyFeedback {
        if self.entries.is_empty() {
            return DailyFeedback {
                messages: Vec::new(),
                overall: FeedbackLevel::Neutral,
            };
        }

        feedback::evaluate_day(&self.day_totals(), &self.targets)
    }
}

//MAYUSCULAS// NOMBRE POR DEFECTO DE UNA COMIDA: "COMIDA N" SEGÚN SU POSICIÓN //
fn default_name_for_position(position: usize) -> String {
    format!("Comida {position}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: i64, meal_index: i32, calories: f64, protein: f64) -> FoodEntry {
        FoodEntry {
            id,
            meal_index,
            name: format!("Alimento {id}"),
            grams: 100.0,
            calories,
            protein,
            carbs: 10.0,
            fat: 5.0,
            sodium: 100.0,
            fiber: 2.0,
        }
    }

    #[test]
    fn estado_inicial_tiene_tres_comidas_por_defecto() {
        let state = AppState::new();
        assert_eq!(state.meal_count(), 3);
        assert_eq!(state.meal_names(), ["Comida 1", "Comida 2", "Comida 3"]);
    }

    #[test]
    fn las_metas_iniciales_salen_del_perfil_por_defecto() {
        let state = AppState::new();
        assert_eq!(state.targets(), targets::default_targets());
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

    #[test]
    fn los_totales_separan_comidas_y_suman_el_dia() {
        let mut state = AppState::new();
        state.add_entry(entry(1, 0, 200.0, 10.0));
        state.add_entry(entry(2, 0, 100.0, 5.0));
        state.add_entry(entry(3, 1, 300.0, 20.0));

        assert_eq!(state.meal_totals(0).calories, 300.0);
        assert_eq!(state.meal_totals(0).protein, 15.0);
        assert_eq!(state.meal_totals(1).calories, 300.0);
        assert_eq!(state.meal_totals(2).calories, 0.0);
        assert_eq!(state.day_totals().calories, 600.0);
        assert_eq!(state.day_totals().grams, 300.0);
    }

    #[test]
    fn editar_y_eliminar_entradas_actualiza_los_totales() {
        let mut state = AppState::new();
        state.add_entry(entry(1, 0, 200.0, 10.0));

        let mut edited = entry(1, 0, 500.0, 30.0);
        edited.name = "Editado".to_string();
        state.replace_entry(edited);
        assert_eq!(state.meal_totals(0).calories, 500.0);
        assert_eq!(state.entries()[0].name, "Editado");

        state.remove_entry(1);
        assert!(state.entries().is_empty());
        assert_eq!(state.day_totals().calories, 0.0);
    }

    #[test]
    fn las_comidas_vacias_no_generan_feedback() {
        let state = AppState::new();
        let meals = state.meals();

        assert_eq!(meals.len(), 3);
        assert!(meals.iter().all(|meal| meal.messages.is_empty()));
        assert!(
            meals
                .iter()
                .all(|meal| meal.overall == FeedbackLevel::Neutral)
        );
        assert!(state.daily().messages.is_empty());
    }

    #[test]
    fn reducir_comidas_excluye_sus_entradas_del_total_del_dia() {
        let mut state = AppState::new();
        state.resize_meals(5);
        state.add_entry(entry(1, 0, 100.0, 5.0));
        state.add_entry(entry(2, 4, 900.0, 40.0));
        assert_eq!(state.day_totals().calories, 1000.0);

        state.resize_meals(3);
        assert_eq!(state.day_totals().calories, 100.0);

        state.resize_meals(5);
        assert_eq!(state.day_totals().calories, 1000.0);
    }

    #[test]
    fn el_feedback_de_la_comida_cambia_al_anadir_alimentos() {
        let mut state = AppState::new();
        state.add_entry(entry(1, 0, 400.0, 20.0));

        let meals = state.meals();
        assert_eq!(meals[0].entry_count, 1);
        assert!(!meals[0].messages.is_empty());
        assert!(meals[1].messages.is_empty());
        assert!(!state.daily().messages.is_empty());
    }
}
