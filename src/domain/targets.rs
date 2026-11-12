//MAYUSCULAS// OBJETIVOS DIARIOS POR DEFECTO Y PROGRESO DE LAS BARRAS //

//MAYUSCULAS// VALORES OMS/FAO PARA ADULTO PROMEDIO; SE PERSONALIZARÁN EN CAPA 2 //
pub const DEFAULT_CALORIES: f64 = 2000.0;
pub const DEFAULT_PROTEIN: f64 = 120.0;
pub const DEFAULT_CARBS: f64 = 250.0;
pub const DEFAULT_FAT: f64 = 70.0;

//MAYUSCULAS// PROGRESO HACIA UN OBJETIVO, ENTRE 0 Y 1; CERO SI EL OBJETIVO NO ES VÁLIDO //
pub fn fill_ratio(value: f64, target: f64) -> f32 {
    if target > 0.0 && value.is_finite() {
        (value / target).clamp(0.0, 1.0) as f32
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sin_consumo_no_llena_la_barra() {
        assert_eq!(fill_ratio(0.0, DEFAULT_PROTEIN), 0.0);
    }

    #[test]
    fn la_mitad_del_objetivo_llena_la_mitad() {
        assert_eq!(fill_ratio(60.0, DEFAULT_PROTEIN), 0.5);
    }

    #[test]
    fn alcanzar_el_objetivo_llena_la_barra() {
        assert_eq!(fill_ratio(DEFAULT_PROTEIN, DEFAULT_PROTEIN), 1.0);
    }

    #[test]
    fn superar_el_objetivo_no_desborda_la_barra() {
        assert_eq!(fill_ratio(300.0, DEFAULT_PROTEIN), 1.0);
    }

    #[test]
    fn un_objetivo_cero_no_divide_por_cero() {
        assert_eq!(fill_ratio(60.0, 0.0), 0.0);
    }

    #[test]
    fn un_valor_negativo_no_llena_la_barra() {
        assert_eq!(fill_ratio(-10.0, DEFAULT_PROTEIN), 0.0);
    }

    #[test]
    fn un_valor_nan_no_llena_la_barra() {
        assert_eq!(fill_ratio(f64::NAN, DEFAULT_PROTEIN), 0.0);
    }
}
