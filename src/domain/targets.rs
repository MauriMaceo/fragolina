//MAYUSCULAS// METAS DIARIAS CALCULADAS DESDE EL PERFIL Y PROGRESO DE LAS BARRAS //

use super::profile::{Gender, UserProfile};

//MAYUSCULAS// METAS DIARIAS DE ENERGÍA Y MACROS //
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Targets {
    pub calories: f64,
    pub protein: f64,
    pub carbs: f64,
    pub fat: f64,
}

//MAYUSCULAS// CALORÍAS MÍNIMAS DE SEGURIDAD SEGÚN EL GÉNERO //
const MIN_CALORIES_MALE: f64 = 1500.0;
const MIN_CALORIES_FEMALE: f64 = 1200.0;
const MIN_CALORIES_OTHER: f64 = 1350.0;

//MAYUSCULAS// PORCENTAJE DE ENERGÍA EN GRASA Y PROTEÍNA MÁXIMA POR KILO //
const FAT_ENERGY_RATIO: f64 = 0.25;
const FAT_ENERGY_RATIO_MIN: f64 = 0.20;
const PROTEIN_PER_KG_MAX: f64 = 2.5;

//MAYUSCULAS// CALCULA LAS METAS APLICANDO FÓRMULA, OBJETIVO Y CLAMPS //
pub fn compute_targets(profile: &UserProfile) -> Targets {
    let profile = profile.clone().sanitized();

    let calories = (profile.total_energy_expenditure() * profile.goal.calorie_factor())
        .max(min_calories(profile.gender));

    let protein = (profile.weight_kg * profile.goal.protein_per_kg())
        .min(profile.weight_kg * PROTEIN_PER_KG_MAX);

    //MAYUSCULAS// LA GRASA NUNCA BAJA DEL 20 % DE LAS CALORÍAS (FUNCIÓN HORMONAL) //
    let fat_floor = calories * FAT_ENERGY_RATIO_MIN / 9.0;
    let fat = (calories * FAT_ENERGY_RATIO / 9.0).max(fat_floor);

    let carbs = ((calories - protein * 4.0 - fat * 9.0) / 4.0).max(0.0);

    Targets {
        calories,
        protein,
        carbs,
        fat,
    }
}

//MAYUSCULAS// METAS POR DEFECTO CON EL PERFIL INICIAL //
pub fn default_targets() -> Targets {
    compute_targets(&UserProfile::default())
}

//MAYUSCULAS// PROGRESO HACIA UN OBJETIVO, ENTRE 0 Y 1; CERO SI EL OBJETIVO NO ES VÁLIDO //
pub fn fill_ratio(value: f64, target: f64) -> f32 {
    if target > 0.0 && value.is_finite() {
        (value / target).clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

//MAYUSCULAS// SUELO CALÓRICO DE SEGURIDAD SEGÚN EL GÉNERO //
fn min_calories(gender: Gender) -> f64 {
    match gender {
        Gender::Male => MIN_CALORIES_MALE,
        Gender::Female => MIN_CALORIES_FEMALE,
        Gender::Other => MIN_CALORIES_OTHER,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::profile::{ActivityLevel, Goal};

    //MAYUSCULAS// COMPRUEBA QUE LOS MACROS CUADRAN CON LAS CALORÍAS OBJETIVO //
    fn assert_macros_consistent(targets: Targets) {
        let total = targets.protein * 4.0 + targets.carbs * 4.0 + targets.fat * 9.0;
        assert!(
            (total - targets.calories).abs() < 1.0,
            "macros {total} no cuadran con {} kcal",
            targets.calories
        );
    }

    fn profile(gender: Gender, weight_kg: f64, activity: ActivityLevel, goal: Goal) -> UserProfile {
        UserProfile {
            name: String::new(),
            age: 30,
            gender,
            weight_kg,
            height_cm: 170.0,
            activity,
            goal,
        }
    }

    #[test]
    fn el_hombre_sedentario_obtiene_menos_calorias_que_el_activo() {
        let sedentary = compute_targets(&profile(
            Gender::Male,
            70.0,
            ActivityLevel::Sedentary,
            Goal::Maintain,
        ));
        let active = compute_targets(&profile(
            Gender::Male,
            70.0,
            ActivityLevel::Intense,
            Goal::Maintain,
        ));

        assert!(active.calories > sedentary.calories);
        assert_macros_consistent(sedentary);
        assert_macros_consistent(active);
    }

    #[test]
    fn perder_peso_reduce_y_ganar_musculo_aumenta_las_calorias() {
        let maintain = compute_targets(&profile(
            Gender::Male,
            80.0,
            ActivityLevel::Moderate,
            Goal::Maintain,
        ));
        let lose = compute_targets(&profile(
            Gender::Male,
            80.0,
            ActivityLevel::Moderate,
            Goal::Lose,
        ));
        let muscle = compute_targets(&profile(
            Gender::Male,
            80.0,
            ActivityLevel::Moderate,
            Goal::Muscle,
        ));

        assert!(lose.calories < maintain.calories);
        assert!(muscle.calories > maintain.calories);
        assert!(muscle.protein > maintain.protein);
        assert_macros_consistent(lose);
        assert_macros_consistent(muscle);
    }

    #[test]
    fn una_mujer_pequena_sedentaria_nunca_baja_de_1200_kcal() {
        let targets = compute_targets(&profile(
            Gender::Female,
            50.0,
            ActivityLevel::Sedentary,
            Goal::Lose,
        ));

        assert!(targets.calories >= MIN_CALORIES_FEMALE);
        assert_macros_consistent(targets);
    }

    #[test]
    fn un_hombre_sedentario_nunca_baja_de_1500_kcal() {
        let targets = compute_targets(&profile(
            Gender::Male,
            40.0,
            ActivityLevel::Sedentary,
            Goal::Lose,
        ));

        assert!(targets.calories >= MIN_CALORIES_MALE);
        assert_macros_consistent(targets);
    }

    #[test]
    fn la_proteina_no_supera_el_maximo_por_kilo() {
        for goal in [Goal::Lose, Goal::Maintain, Goal::Gain, Goal::Muscle] {
            let targets =
                compute_targets(&profile(Gender::Male, 90.0, ActivityLevel::Moderate, goal));
            assert!(targets.protein <= 90.0 * PROTEIN_PER_KG_MAX + 1e-9);
        }
    }

    #[test]
    fn la_grasa_respeta_el_minimo_hormonal() {
        for goal in [Goal::Lose, Goal::Maintain, Goal::Gain, Goal::Muscle] {
            let targets =
                compute_targets(&profile(Gender::Female, 60.0, ActivityLevel::Light, goal));
            assert!(targets.fat * 9.0 >= targets.calories * FAT_ENERGY_RATIO_MIN - 1e-9);
        }
    }

    #[test]
    fn los_carbohidratos_nunca_son_negativos() {
        let targets = compute_targets(&profile(
            Gender::Female,
            30.0,
            ActivityLevel::Sedentary,
            Goal::Lose,
        ));
        assert!(targets.carbs >= 0.0);
    }

    #[test]
    fn sin_consumo_no_llena_la_barra() {
        assert_eq!(fill_ratio(0.0, 120.0), 0.0);
    }

    #[test]
    fn la_mitad_del_objetivo_llena_la_mitad() {
        assert_eq!(fill_ratio(60.0, 120.0), 0.5);
    }

    #[test]
    fn alcanzar_el_objetivo_llena_la_barra() {
        assert_eq!(fill_ratio(120.0, 120.0), 1.0);
    }

    #[test]
    fn superar_el_objetivo_no_desborda_la_barra() {
        assert_eq!(fill_ratio(300.0, 120.0), 1.0);
    }

    #[test]
    fn un_objetivo_cero_no_divide_por_cero() {
        assert_eq!(fill_ratio(60.0, 0.0), 0.0);
    }

    #[test]
    fn un_valor_negativo_no_llena_la_barra() {
        assert_eq!(fill_ratio(-10.0, 120.0), 0.0);
    }

    #[test]
    fn un_valor_nan_no_llena_la_barra() {
        assert_eq!(fill_ratio(f64::NAN, 120.0), 0.0);
    }
}
