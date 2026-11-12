//MAYUSCULAS// MODELOS DE DOMINIO COMPARTIDOS POR TODAS LAS CAPAS //

//MAYUSCULAS// ENTRADA DE ALIMENTO CON MACROS Y MICRONUTRIENTES CLAVE //
#[derive(Debug, Clone, PartialEq)]
pub struct FoodEntry {
    pub id: i64,
    pub meal_index: i32,
    pub name: String,
    pub grams: f64,
    pub calories: f64,
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
    pub sodium: f64,
    pub fiber: f64,
}

//MAYUSCULAS// DATOS EDITABLES DE UN ALIMENTO ANTES DE PERSISTIRLO //
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FoodInput {
    pub name: String,
    pub grams: f64,
    pub calories: f64,
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
    pub sodium: f64,
    pub fiber: f64,
}

impl FoodInput {
    //MAYUSCULAS// RECORTA EL NOMBRE Y LLEVA CUALQUIER VALOR INVÁLIDO A CERO //
    pub fn sanitized(mut self) -> Self {
        self.name = self.name.trim().to_string();
        self.grams = non_negative(self.grams);
        self.calories = non_negative(self.calories);
        self.protein = non_negative(self.protein);
        self.carbs = non_negative(self.carbs);
        self.fat = non_negative(self.fat);
        self.sodium = non_negative(self.sodium);
        self.fiber = non_negative(self.fiber);
        self
    }

    //MAYUSCULAS// UN ALIMENTO NECESITA UN NOMBRE PARA PODER GUARDARSE //
    pub fn is_valid(&self) -> bool {
        !self.name.is_empty()
    }
}

//MAYUSCULAS// CONVIERTE EN CERO TODO VALOR NEGATIVO, INFINITO O NAN //
fn non_negative(value: f64) -> f64 {
    if value.is_finite() && value > 0.0 {
        value
    } else {
        0.0
    }
}

//MAYUSCULAS// TOTALES AGREGADOS DE UNA COMIDA O DEL DÍA //
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct MealTotals {
    pub calories: f64,
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
    pub sodium: f64,
    pub fiber: f64,
    pub grams: f64,
}

impl MealTotals {
    //MAYUSCULAS// SUMA TODAS LAS ENTRADAS RECIBIDAS EN UN ÚNICO TOTAL //
    pub fn from_entries<'a>(entries: impl Iterator<Item = &'a FoodEntry>) -> Self {
        let mut totals = Self::default();
        for entry in entries {
            totals.calories += entry.calories;
            totals.protein += entry.protein;
            totals.carbs += entry.carbs;
            totals.fat += entry.fat;
            totals.sodium += entry.sodium;
            totals.fiber += entry.fiber;
            totals.grams += entry.grams;
        }
        totals
    }

    //MAYUSCULAS// PROPORCIÓN DE ENERGÍA PROCEDENTE DE LA GRASA (0 A 1) //
    pub fn fat_energy_ratio(&self) -> f64 {
        if self.calories > 0.0 {
            self.fat * 9.0 / self.calories
        } else {
            0.0
        }
    }

    //MAYUSCULAS// CALORÍAS POR GRAMO; CERO SI NO HAY PESO REGISTRADO //
    pub fn calorie_density(&self) -> f64 {
        if self.grams > 0.0 {
            self.calories / self.grams
        } else {
            0.0
        }
    }
}

//MAYUSCULAS// NIVEL DE UN MENSAJE DE FEEDBACK NUTRICIONAL //
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeedbackLevel {
    Neutral,
    Good,
    Warning,
}

impl FeedbackLevel {
    //MAYUSCULAS// CÓDIGO NUMÉRICO QUE CONSUME LA UI: 0 NEUTRAL, 1 GOOD, 2 WARNING //
    pub fn code(self) -> i32 {
        match self {
            Self::Neutral => 0,
            Self::Good => 1,
            Self::Warning => 2,
        }
    }
}

//MAYUSCULAS// MENSAJE CONCRETO DE UNA REGLA NUTRICIONAL //
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedbackMessage {
    pub level: FeedbackLevel,
    pub title: String,
    pub detail: String,
}

//MAYUSCULAS// RESULTADO DEL ANÁLISIS DE UNA COMIDA //
#[derive(Debug, Clone, PartialEq)]
pub struct MealFeedback {
    pub meal_index: i32,
    pub messages: Vec<FeedbackMessage>,
    pub overall: FeedbackLevel,
}

//MAYUSCULAS// RESULTADO DEL ANÁLISIS DEL DÍA COMPLETO //
#[derive(Debug, Clone, PartialEq)]
pub struct DailyFeedback {
    pub messages: Vec<FeedbackMessage>,
    pub overall: FeedbackLevel,
}

//MAYUSCULAS// VISTA DE UNA COMIDA LISTA PARA PUBLICAR EN LA UI //
#[derive(Debug, Clone, PartialEq)]
pub struct MealView {
    pub index: i32,
    pub name: String,
    pub entry_count: i32,
    pub totals: MealTotals,
    pub messages: Vec<FeedbackMessage>,
    pub overall: FeedbackLevel,
}
