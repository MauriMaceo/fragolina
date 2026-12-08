//MAYUSCULAS// MOTOR DE REGLAS NUTRICIONALES CAPA 1 (REFERENCIAS OMS/FAO) //

use super::models::{DailyFeedback, FeedbackLevel, FeedbackMessage, MealFeedback, MealTotals};
use super::targets::Targets;

//MAYUSCULAS// UMBRALES DE SODIO: 2000 MG AL DÍA REPARTIDOS EN TRES COMIDAS //
const SODIUM_MEAL_MAX: f64 = 666.0;
const SODIUM_DAY_MAX: f64 = 2000.0;

//MAYUSCULAS// UMBRALES DE FIBRA: 25 G AL DÍA REPARTIDOS EN TRES COMIDAS //
const FIBER_MEAL_MIN: f64 = 8.0;
const FIBER_DAY_MIN: f64 = 25.0;

//MAYUSCULAS// LÍMITE OMS DE ENERGÍA PROCEDENTE DE LA GRASA //
const FAT_ENERGY_RATIO_MAX: f64 = 0.30;

//MAYUSCULAS// DENSIDAD CALÓRICA MÁXIMA POR COMIDA Y POR DÍA (KCAL/G) //
const DENSITY_MEAL_MAX: f64 = 3.0;
const DENSITY_DAY_MAX: f64 = 2.5;

//MAYUSCULAS// CALORÍAS MÍNIMAS PARA QUE LAS REGLAS TENGAN SENTIDO //
const MIN_CALORIES_MEAL: f64 = 100.0;
const MIN_CALORIES_DAY: f64 = 500.0;

//MAYUSCULAS// ÁMBITO DE EVALUACIÓN DE UNA REGLA //
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scope {
    PerMeal,
    PerDay,
}

//MAYUSCULAS// CONTEXTO QUE RECIBE CADA REGLA PARA EVALUARSE //
pub struct RuleContext<'a> {
    pub totals: &'a MealTotals,
    pub targets: &'a Targets,
    pub scope: Scope,
}

//MAYUSCULAS// PROTEÍNA MÍNIMA POR COMIDA: UN TERCIO DE LA META DIARIA //
fn protein_meal_min(targets: &Targets) -> f64 {
    (targets.protein / 3.0).max(0.0)
}

//MAYUSCULAS// PROTEÍNA MÍNIMA DIARIA: LA META COMPLETA DEL PERFIL //
fn protein_day_min(targets: &Targets) -> f64 {
    targets.protein.max(0.0)
}

//MAYUSCULAS// CONTRATO COMÚN DE TODAS LAS REGLAS NUTRICIONALES //
pub trait NutritionRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage>;
}

//MAYUSCULAS// REGLA 1: CANTIDAD DE PROTEÍNA SUFICIENTE //
struct ProteinRule;

impl NutritionRule for ProteinRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage> {
        let protein = context.totals.protein;
        let meal_min = protein_meal_min(context.targets);
        let day_min = protein_day_min(context.targets);

        match context.scope {
            Scope::PerMeal if protein >= meal_min => Some(message(
                FeedbackLevel::Good,
                "Buena cantidad de proteína",
                format!("{protein:.1} g en esta comida"),
            )),
            Scope::PerMeal => Some(message(
                FeedbackLevel::Warning,
                "Proteína baja",
                format!("{protein:.1} g; se recomiendan {meal_min:.0} g por comida"),
            )),
            Scope::PerDay if protein >= day_min => Some(message(
                FeedbackLevel::Good,
                "Proteína diaria suficiente",
                format!("{protein:.1} g de {day_min:.0} g recomendados"),
            )),
            Scope::PerDay => Some(message(
                FeedbackLevel::Warning,
                "Proteína baja",
                format!("{protein:.1} g de {day_min:.0} g recomendados al día"),
            )),
        }
    }
}

//MAYUSCULAS// REGLA 2: EXCESO DE SODIO //
struct SodiumRule;

impl NutritionRule for SodiumRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage> {
        let sodium = context.totals.sodium;

        match context.scope {
            Scope::PerMeal if sodium > SODIUM_MEAL_MAX => Some(message(
                FeedbackLevel::Warning,
                "Alta en sodio",
                format!("{sodium:.0} mg (límite OMS: 2000 mg/día)"),
            )),
            Scope::PerDay if sodium > SODIUM_DAY_MAX => Some(message(
                FeedbackLevel::Warning,
                "Sodio diario elevado",
                format!("{sodium:.0} mg (límite OMS: 2000 mg/día)"),
            )),
            _ => None,
        }
    }
}

//MAYUSCULAS// REGLA 3: FIBRA INSUFICIENTE //
struct FiberRule;

impl NutritionRule for FiberRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage> {
        let totals = context.totals;
        let detail = "Considera añadir verduras, fruta o legumbres".to_string();

        match context.scope {
            Scope::PerMeal
                if totals.fiber < FIBER_MEAL_MIN && totals.calories > MIN_CALORIES_MEAL =>
            {
                Some(message(FeedbackLevel::Warning, "Baja en fibra", detail))
            }
            Scope::PerDay if totals.fiber < FIBER_DAY_MIN && totals.calories > MIN_CALORIES_DAY => {
                Some(message(FeedbackLevel::Warning, "Fibra diaria baja", detail))
            }
            _ => None,
        }
    }
}

//MAYUSCULAS// REGLA 4: EXCESO DE ENERGÍA PROCEDENTE DE LA GRASA //
struct FatRule;

impl NutritionRule for FatRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage> {
        let totals = context.totals;
        if totals.calories <= MIN_CALORIES_MEAL {
            return None;
        }

        let ratio = totals.fat_energy_ratio();
        if ratio <= FAT_ENERGY_RATIO_MAX {
            return None;
        }

        let detail = format!(
            "{:.0}% de energía de grasa (OMS recomienda <30%)",
            ratio * 100.0
        );

        match context.scope {
            Scope::PerMeal => Some(message(FeedbackLevel::Warning, "Grasa elevada", detail)),
            Scope::PerDay => Some(message(
                FeedbackLevel::Warning,
                "Grasa diaria elevada",
                detail,
            )),
        }
    }
}

//MAYUSCULAS// REGLA 5: DENSIDAD CALÓRICA ALTA (KCAL POR GRAMO) //
struct DensityRule;

impl NutritionRule for DensityRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage> {
        let totals = context.totals;
        let density = totals.calorie_density();
        let detail = format!("{density:.1} kcal/g");

        match context.scope {
            Scope::PerMeal if totals.grams > 0.0 && density > DENSITY_MEAL_MAX => Some(message(
                FeedbackLevel::Warning,
                "Comida muy densa en calorías",
                detail,
            )),
            Scope::PerDay if totals.grams > 0.0 && density > DENSITY_DAY_MAX => Some(message(
                FeedbackLevel::Warning,
                "Densidad calórica diaria alta",
                detail,
            )),
            _ => None,
        }
    }
}

//MAYUSCULAS// REGLA 6: BALANCE GLOBAL DE MACROS Y FIBRA //
struct BalanceRule;

impl NutritionRule for BalanceRule {
    fn evaluate(&self, context: &RuleContext<'_>) -> Option<FeedbackMessage> {
        let totals = context.totals;
        let meal_min = protein_meal_min(context.targets);
        let day_min = protein_day_min(context.targets);
        let fat_ok = totals.calories <= 0.0 || totals.fat_energy_ratio() <= FAT_ENERGY_RATIO_MAX;

        match context.scope {
            Scope::PerMeal
                if totals.protein >= meal_min && fat_ok && totals.fiber >= FIBER_MEAL_MIN =>
            {
                Some(message(
                    FeedbackLevel::Good,
                    "Comida balanceada",
                    "Proteína, grasa y fibra en rango".to_string(),
                ))
            }
            Scope::PerDay
                if totals.protein >= day_min && fat_ok && totals.fiber >= FIBER_DAY_MIN =>
            {
                Some(message(
                    FeedbackLevel::Good,
                    "Día balanceado",
                    "Proteína, grasa y fibra en rango".to_string(),
                ))
            }
            _ => None,
        }
    }
}

//MAYUSCULAS// REGISTRO DE REGLAS QUE SE APLICAN EN CADA EVALUACIÓN //
fn rules() -> [&'static dyn NutritionRule; 6] {
    [
        &ProteinRule,
        &SodiumRule,
        &FiberRule,
        &FatRule,
        &DensityRule,
        &BalanceRule,
    ]
}

//MAYUSCULAS// EVALÚA UNA COMIDA CON TODAS LAS REGLAS DE LA CAPA 1 //
pub fn evaluate_meal(meal_index: i32, totals: &MealTotals, targets: &Targets) -> MealFeedback {
    let (messages, overall) = evaluate(totals, targets, Scope::PerMeal);
    MealFeedback {
        meal_index,
        messages,
        overall,
    }
}

//MAYUSCULAS// EVALÚA EL DÍA COMPLETO CON TODAS LAS REGLAS DE LA CAPA 1 //
pub fn evaluate_day(totals: &MealTotals, targets: &Targets) -> DailyFeedback {
    let (messages, overall) = evaluate(totals, targets, Scope::PerDay);
    DailyFeedback { messages, overall }
}

//MAYUSCULAS// EJECUTA EL REGISTRO DE REGLAS Y AGREGA EL RESULTADO //
fn evaluate(
    totals: &MealTotals,
    targets: &Targets,
    scope: Scope,
) -> (Vec<FeedbackMessage>, FeedbackLevel) {
    let context = RuleContext {
        totals,
        targets,
        scope,
    };
    let messages: Vec<FeedbackMessage> = rules()
        .iter()
        .filter_map(|rule| rule.evaluate(&context))
        .collect();

    let overall = aggregate(&messages);
    (messages, overall)
}

//MAYUSCULAS// WARNING GANA A GOOD; GOOD GANA A NEUTRAL //
fn aggregate(messages: &[FeedbackMessage]) -> FeedbackLevel {
    if messages
        .iter()
        .any(|message| message.level == FeedbackLevel::Warning)
    {
        FeedbackLevel::Warning
    } else if messages
        .iter()
        .any(|message| message.level == FeedbackLevel::Good)
    {
        FeedbackLevel::Good
    } else {
        FeedbackLevel::Neutral
    }
}

//MAYUSCULAS// CONSTRUYE UN MENSAJE DE FEEDBACK CON SU NIVEL //
fn message(level: FeedbackLevel, title: &str, detail: String) -> FeedbackMessage {
    FeedbackMessage {
        level,
        title: title.to_string(),
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn totals(
        calories: f64,
        protein: f64,
        fat: f64,
        fiber: f64,
        sodium: f64,
        grams: f64,
    ) -> MealTotals {
        MealTotals {
            calories,
            protein,
            carbs: 0.0,
            fat,
            sodium,
            fiber,
            grams,
        }
    }

    fn titles(feedback: &[FeedbackMessage]) -> Vec<&str> {
        feedback.iter().map(|m| m.title.as_str()).collect()
    }

    //MAYUSCULAS// METAS FIJAS DE PRUEBA: 50 G DE PROTEÍNA REPARTIDOS EN TRES COMIDAS //
    fn test_targets() -> Targets {
        Targets {
            calories: 2000.0,
            protein: 50.0,
            carbs: 250.0,
            fat: 70.0,
        }
    }

    #[test]
    fn comida_equilibrada_da_good() {
        let result = evaluate_meal(
            0,
            &totals(400.0, 20.0, 8.0, 10.0, 300.0, 300.0),
            &test_targets(),
        );
        assert!(titles(&result.messages).contains(&"Buena cantidad de proteína"));
        assert!(titles(&result.messages).contains(&"Comida balanceada"));
        assert_eq!(result.overall, FeedbackLevel::Good);
    }

    #[test]
    fn proteina_baja_da_warning_por_comida_y_por_dia() {
        let meal = evaluate_meal(
            0,
            &totals(300.0, 5.0, 5.0, 10.0, 200.0, 200.0),
            &test_targets(),
        );
        assert!(titles(&meal.messages).contains(&"Proteína baja"));
        assert_eq!(meal.overall, FeedbackLevel::Warning);

        let day = evaluate_day(
            &totals(900.0, 30.0, 15.0, 30.0, 500.0, 800.0),
            &test_targets(),
        );
        assert!(titles(&day.messages).contains(&"Proteína baja"));
        assert_eq!(day.overall, FeedbackLevel::Warning);
    }

    #[test]
    fn sodio_alto_solo_dispara_por_encima_del_umbral() {
        let ok = evaluate_meal(
            0,
            &totals(300.0, 20.0, 5.0, 10.0, 666.0, 200.0),
            &test_targets(),
        );
        assert!(!titles(&ok.messages).contains(&"Alta en sodio"));

        let alto = evaluate_meal(
            0,
            &totals(300.0, 20.0, 5.0, 10.0, 667.0, 200.0),
            &test_targets(),
        );
        assert!(titles(&alto.messages).contains(&"Alta en sodio"));

        let dia = evaluate_day(
            &totals(900.0, 60.0, 15.0, 30.0, 2001.0, 800.0),
            &test_targets(),
        );
        assert!(titles(&dia.messages).contains(&"Sodio diario elevado"));
    }

    #[test]
    fn fibra_baja_necesita_calorias_suficientes() {
        let poco = evaluate_meal(
            0,
            &totals(100.0, 20.0, 5.0, 2.0, 100.0, 100.0),
            &test_targets(),
        );
        assert!(!titles(&poco.messages).contains(&"Baja en fibra"));

        let suficiente = evaluate_meal(
            0,
            &totals(101.0, 20.0, 5.0, 2.0, 100.0, 100.0),
            &test_targets(),
        );
        assert!(titles(&suficiente.messages).contains(&"Baja en fibra"));

        let dia = evaluate_day(
            &totals(501.0, 60.0, 15.0, 20.0, 500.0, 600.0),
            &test_targets(),
        );
        assert!(titles(&dia.messages).contains(&"Fibra diaria baja"));
    }

    #[test]
    fn grasa_alta_por_encima_del_treinta_por_ciento() {
        //MAYUSCULAS// 10 G DE GRASA SON 90 KCAL, EL 30 % EXACTO DE 300 KCAL //
        let limite = evaluate_meal(
            0,
            &totals(300.0, 20.0, 10.0, 10.0, 100.0, 200.0),
            &test_targets(),
        );
        assert!(!titles(&limite.messages).contains(&"Grasa elevada"));

        let exceso = evaluate_meal(
            0,
            &totals(300.0, 20.0, 11.0, 10.0, 100.0, 200.0),
            &test_targets(),
        );
        assert!(titles(&exceso.messages).contains(&"Grasa elevada"));
    }

    #[test]
    fn densidad_calorica_alta_por_comida_y_por_dia() {
        let comida = evaluate_meal(
            0,
            &totals(400.0, 20.0, 10.0, 10.0, 100.0, 100.0),
            &test_targets(),
        );
        assert!(titles(&comida.messages).contains(&"Comida muy densa en calorías"));

        let dia = evaluate_day(
            &totals(600.0, 60.0, 10.0, 30.0, 500.0, 200.0),
            &test_targets(),
        );
        assert!(titles(&dia.messages).contains(&"Densidad calórica diaria alta"));
    }

    #[test]
    fn totales_en_cero_solo_avisan_de_proteina() {
        let result = evaluate_meal(0, &totals(0.0, 0.0, 0.0, 0.0, 0.0, 0.0), &test_targets());
        assert_eq!(titles(&result.messages), ["Proteína baja"]);
        assert_eq!(result.overall, FeedbackLevel::Warning);
    }

    #[test]
    fn el_agregado_prioriza_warning_sobre_good() {
        let result = evaluate_meal(
            0,
            &totals(400.0, 20.0, 5.0, 10.0, 700.0, 300.0),
            &test_targets(),
        );
        assert!(titles(&result.messages).contains(&"Comida balanceada"));
        assert!(titles(&result.messages).contains(&"Alta en sodio"));
        assert_eq!(result.overall, FeedbackLevel::Warning);
    }
}
