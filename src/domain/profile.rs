//MAYUSCULAS// PERFIL DEL USUARIO PARA CALCULAR METAS PERSONALES //

//MAYUSCULAS// GÉNERO BIOLÓGICO USADO POR LA FÓRMULA DE MIFFLIN-ST JEOR //
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
    Other,
}

impl Gender {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Male => "male",
            Self::Female => "female",
            Self::Other => "other",
        }
    }

    //MAYUSCULAS// CUALQUIER VALOR DESCONOCIDO CAE EN MASCULINO POR DEFECTO //
    pub fn from_label(value: &str) -> Self {
        match value {
            "female" => Self::Female,
            "other" => Self::Other,
            _ => Self::Male,
        }
    }
}

//MAYUSCULAS// NIVEL DE ACTIVIDAD FÍSICA DIARIA //
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityLevel {
    Sedentary,
    Light,
    Moderate,
    Intense,
    VeryIntense,
}

impl ActivityLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sedentary => "sedentary",
            Self::Light => "light",
            Self::Moderate => "moderate",
            Self::Intense => "intense",
            Self::VeryIntense => "very_intense",
        }
    }

    pub fn from_label(value: &str) -> Self {
        match value {
            "sedentary" => Self::Sedentary,
            "light" => Self::Light,
            "intense" => Self::Intense,
            "very_intense" => Self::VeryIntense,
            _ => Self::Moderate,
        }
    }

    //MAYUSCULAS// FACTOR DE GASTO ENERGÉTICO TOTAL SOBRE LA TASA BASAL //
    pub fn factor(self) -> f64 {
        match self {
            Self::Sedentary => 1.2,
            Self::Light => 1.375,
            Self::Moderate => 1.55,
            Self::Intense => 1.725,
            Self::VeryIntense => 1.9,
        }
    }
}

//MAYUSCULAS// OBJETIVO NUTRICIONAL ELEGIDO POR EL USUARIO //
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Goal {
    Lose,
    Maintain,
    Gain,
    Muscle,
}

impl Goal {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Lose => "lose",
            Self::Maintain => "maintain",
            Self::Gain => "gain",
            Self::Muscle => "muscle",
        }
    }

    pub fn from_label(value: &str) -> Self {
        match value {
            "lose" => Self::Lose,
            "gain" => Self::Gain,
            "muscle" => Self::Muscle,
            _ => Self::Maintain,
        }
    }

    //MAYUSCULAS// AJUSTE CALÓRICO SOBRE EL GASTO ENERGÉTICO TOTAL //
    pub fn calorie_factor(self) -> f64 {
        match self {
            Self::Lose => 0.80,
            Self::Maintain => 1.0,
            Self::Gain => 1.15,
            Self::Muscle => 1.10,
        }
    }

    //MAYUSCULAS// GRAMOS DE PROTEÍNA POR KILO DE PESO CORPORAL //
    pub fn protein_per_kg(self) -> f64 {
        match self {
            Self::Lose => 1.8,
            Self::Maintain => 1.6,
            Self::Gain => 1.8,
            Self::Muscle => 2.0,
        }
    }
}

//MAYUSCULAS// LONGITUD MÁXIMA DEL NOMBRE MOSTRADO EN LA CABECERA //
const NAME_MAX_CHARS: usize = 40;

//MAYUSCULAS// DATOS DEL USUARIO QUE ALIMENTAN EL CÁLCULO DE METAS //
#[derive(Debug, Clone, PartialEq)]
pub struct UserProfile {
    pub name: String,
    pub age: i32,
    pub gender: Gender,
    pub weight_kg: f64,
    pub height_cm: f64,
    pub activity: ActivityLevel,
    pub goal: Goal,
}

impl Default for UserProfile {
    fn default() -> Self {
        Self {
            name: String::new(),
            age: 30,
            gender: Gender::Male,
            weight_kg: 70.0,
            height_cm: 170.0,
            activity: ActivityLevel::Moderate,
            goal: Goal::Maintain,
        }
    }
}

impl UserProfile {
    //MAYUSCULAS// LIMITA LOS DATOS A RANGOS FISIOLÓGICOS RAZONABLES //
    pub fn sanitized(mut self) -> Self {
        self.name = self.name.trim().chars().take(NAME_MAX_CHARS).collect();
        self.age = self.age.clamp(14, 100);
        self.weight_kg = clamp_value(self.weight_kg, 30.0, 300.0, 70.0);
        self.height_cm = clamp_value(self.height_cm, 120.0, 250.0, 170.0);
        self
    }

    //MAYUSCULAS// TASA METABÓLICA BASAL SEGÚN MIFFLIN-ST JEOR //
    pub fn basal_metabolic_rate(&self) -> f64 {
        let base = (10.0 * self.weight_kg) + (6.25 * self.height_cm) - (5.0 * f64::from(self.age));

        match self.gender {
            Gender::Male => base + 5.0,
            Gender::Female => base - 161.0,
            Gender::Other => base - 78.0,
        }
    }

    //MAYUSCULAS// GASTO ENERGÉTICO TOTAL: BASAL POR FACTOR DE ACTIVIDAD //
    pub fn total_energy_expenditure(&self) -> f64 {
        self.basal_metabolic_rate() * self.activity.factor()
    }
}

//MAYUSCULAS// SUSTITUYE UN VALOR NO FINITO O FUERA DE RANGO POR EL RESPALDO //
fn clamp_value(value: f64, minimum: f64, maximum: f64, fallback: f64) -> f64 {
    if value.is_finite() {
        value.clamp(minimum, maximum)
    } else {
        fallback
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_perfil_por_defecto_es_sensato() {
        let profile = UserProfile::default();
        assert_eq!(profile.name, "");
        assert_eq!(profile.age, 30);
        assert_eq!(profile.gender, Gender::Male);
        assert!((profile.weight_kg - 70.0).abs() < 1e-9);
        assert!((profile.height_cm - 170.0).abs() < 1e-9);
        assert_eq!(profile.activity, ActivityLevel::Moderate);
        assert_eq!(profile.goal, Goal::Maintain);
    }

    #[test]
    fn los_datos_fuera_de_rango_se_recortan() {
        let profile = UserProfile {
            age: 5,
            weight_kg: 10.0,
            height_cm: 300.0,
            ..UserProfile::default()
        }
        .sanitized();

        assert_eq!(profile.age, 14);
        assert!((profile.weight_kg - 30.0).abs() < 1e-9);
        assert!((profile.height_cm - 250.0).abs() < 1e-9);
    }

    #[test]
    fn el_nombre_se_recorta_y_se_limita() {
        let profile = UserProfile {
            name: "  Mauricio con un nombre larguísimo para la cabecera  ".to_string(),
            ..UserProfile::default()
        }
        .sanitized();

        assert_eq!(profile.name.chars().count(), 40);
        assert!(!profile.name.starts_with(' '));
        assert!(!profile.name.ends_with(' '));
    }

    #[test]
    fn la_tmb_sigue_mifflin_st_jeor() {
        let male = UserProfile {
            age: 30,
            gender: Gender::Male,
            weight_kg: 70.0,
            height_cm: 170.0,
            ..UserProfile::default()
        };
        let female = UserProfile {
            gender: Gender::Female,
            ..male.clone()
        };
        let other = UserProfile {
            gender: Gender::Other,
            ..male.clone()
        };

        assert!((male.basal_metabolic_rate() - 1617.5).abs() < 1e-9);
        assert!((female.basal_metabolic_rate() - 1451.5).abs() < 1e-9);
        assert!((other.basal_metabolic_rate() - 1534.5).abs() < 1e-9);
    }

    #[test]
    fn el_gasto_total_aplica_el_factor_de_actividad() {
        let profile = UserProfile::default();
        assert!((profile.total_energy_expenditure() - 1617.5 * 1.55).abs() < 1e-9);
    }

    #[test]
    fn los_enums_sobreviven_a_texto_desconocido() {
        assert_eq!(Gender::from_label("nada"), Gender::Male);
        assert_eq!(ActivityLevel::from_label("nada"), ActivityLevel::Moderate);
        assert_eq!(Goal::from_label("nada"), Goal::Maintain);
    }
}
