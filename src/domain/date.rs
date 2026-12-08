//MAYUSCULAS// FECHAS CIVILES EN UTC SIN DEPENDENCIAS EXTERNAS //

use std::time::{SystemTime, UNIX_EPOCH};

//MAYUSCULAS// ABREVIATURAS DE LOS MESES EN ESPAÑOL //
const MONTHS: [&str; 12] = [
    "ene", "feb", "mar", "abr", "may", "jun", "jul", "ago", "sep", "oct", "nov", "dic",
];

//MAYUSCULAS// NOMBRES DE LOS DÍAS DE LA SEMANA EMPEZANDO EN DOMINGO //
const WEEKDAYS: [&str; 7] = [
    "Domingo",
    "Lunes",
    "Martes",
    "Miércoles",
    "Jueves",
    "Viernes",
    "Sábado",
];

//MAYUSCULAS// ABREVIATURAS DE LOS DÍAS PARA LAS CARDS DEL CALENDARIO, EMPEZANDO EN DOMINGO //
const WEEKDAYS_SHORT: [&str; 7] = ["Dom", "Lun", "Mar", "Mié", "Jue", "Vie", "Sáb"];

//MAYUSCULAS// NOMBRES COMPLETOS DE LOS MESES EN ESPAÑOL //
const MONTHS_LONG: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

//MAYUSCULAS// DÍAS COMPLETOS TRANSCURRIDOS DESDE EL 1 DE ENERO DE 1970 (UTC) //
pub fn days_since_epoch() -> i64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(elapsed) => elapsed.as_secs() as i64 / 86_400,
        Err(_) => 0,
    }
}

//MAYUSCULAS// FECHA DE HOY EN FORMATO ISO "AAAA-MM-DD" PARA LA BASE DE DATOS //
pub fn today_iso() -> String {
    iso_from_days(days_since_epoch())
}

//MAYUSCULAS// FECHA DE HOY EN FORMATO LEGIBLE: "Miércoles 11 nov 2026" //
pub fn today_display() -> String {
    display_from_days(days_since_epoch())
}

//MAYUSCULAS// CONVIERTE UNA FECHA ISO GUARDADA EN TEXTO LEGIBLE PARA LA CABECERA //
pub fn display_from_iso(iso: &str) -> String {
    match iso_to_days(iso) {
        Some(days) => display_from_days(days),
        None => iso.to_string(),
    }
}

//MAYUSCULAS// FECHA CORTA PARA LAS CARDS Y CABECERAS: "Vie 14 nov" SIN AÑO //
pub fn short_display_from_iso(iso: &str) -> String {
    match iso_to_days(iso) {
        Some(days) => {
            let (_, month, day) = civil_from_days(days);
            format!(
                "{} {day} {}",
                short_weekday_from_days(days),
                month_name(month)
            )
        }
        None => iso.to_string(),
    }
}

//MAYUSCULAS// FECHA LARGA PARA LA CABECERA: "Viernes 14 de noviembre de 2026" //
pub fn long_display_from_iso(iso: &str) -> String {
    match iso_to_days(iso) {
        Some(days) => {
            let (year, month, day) = civil_from_days(days);
            format!(
                "{} {day} de {} de {year}",
                weekday_name(days),
                long_month_name(month)
            )
        }
        None => iso.to_string(),
    }
}

//MAYUSCULAS// SUMA O RESTA DÍAS A UNA FECHA ISO; SI ES INVÁLIDA LA DEVUELVE TAL CUAL //
pub fn add_days(iso: &str, delta: i32) -> String {
    match iso_to_days(iso) {
        Some(days) => iso_from_days(days + i64::from(delta)),
        None => iso.to_string(),
    }
}

//MAYUSCULAS// TODOS LOS DÍAS ISO ENTRE DOS FECHAS: INICIO INCLUIDO Y FIN EXCLUIDO //
pub fn dates_between(start: &str, end_exclusive: &str) -> Vec<String> {
    let (Some(start_days), Some(end_days)) = (iso_to_days(start), iso_to_days(end_exclusive))
    else {
        return Vec::new();
    };

    if start_days >= end_days {
        return Vec::new();
    }

    (start_days..end_days).map(iso_from_days).collect()
}

//MAYUSCULAS// NOMBRE CORTO DEL DÍA A PARTIR DE LOS DÍAS DESDE EPOCH //
fn short_weekday_from_days(days: i64) -> &'static str {
    let index = (days + 4).rem_euclid(7) as usize;
    WEEKDAYS_SHORT.get(index).copied().unwrap_or("")
}

//MAYUSCULAS// NOMBRE ABREVIADO DEL MES (1 = ENERO) //
fn month_name(month: u32) -> &'static str {
    MONTHS
        .get((month as usize).saturating_sub(1))
        .copied()
        .unwrap_or("")
}

//MAYUSCULAS// NOMBRE COMPLETO DEL MES (1 = ENERO) //
fn long_month_name(month: u32) -> &'static str {
    MONTHS_LONG
        .get((month as usize).saturating_sub(1))
        .copied()
        .unwrap_or("")
}

//MAYUSCULAS// CONVIERTE DÍAS DESDE EPOCH A UNA FECHA ISO "AAAA-MM-DD" //
pub fn iso_from_days(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

//MAYUSCULAS// FECHA LEGIBLE A PARTIR DE LOS DÍAS DESDE EPOCH //
pub fn display_from_days(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{} {day} {} {year}", weekday_name(days), month_name(month))
}

//MAYUSCULAS// AÑO, MES Y DÍA A PARTIR DE LOS DÍAS DESDE EPOCH (ALGORITMO DE HINNANT) //
pub fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let shifted = days + 719_468;
    let era = if shifted >= 0 {
        shifted
    } else {
        shifted - 146_096
    } / 146_097;
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_position = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_position + 2) / 5 + 1) as u32;
    let month = if month_position < 10 {
        month_position + 3
    } else {
        month_position - 9
    } as u32;
    let year = if month <= 2 { year + 1 } else { year };

    (year as i32, month, day)
}

//MAYUSCULAS// DÍAS DESDE EPOCH A PARTIR DE AÑO, MES Y DÍA (ALGORITMO DE HINNANT) //
pub fn days_from_civil(year: i32, month: u32, day: u32) -> i64 {
    let year = i64::from(year) - i64::from(month <= 2);
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_position = i64::from(if month > 2 { month - 3 } else { month + 9 });
    let day_of_year = (153 * month_position + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;

    era * 146_097 + day_of_era - 719_468
}

//MAYUSCULAS// CONVIERTE TEXTO ISO "AAAA-MM-DD" A DÍAS DESDE EPOCH //
pub fn iso_to_days(iso: &str) -> Option<i64> {
    let mut parts = iso.split('-');
    let year = parts.next()?.parse::<i32>().ok()?;
    let month = parts.next()?.parse::<u32>().ok()?;
    let day = parts.next()?.parse::<u32>().ok()?;

    if !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }

    Some(days_from_civil(year, month, day))
}

//MAYUSCULAS// NOMBRE DEL DÍA DE LA SEMANA; EL 1 DE ENERO DE 1970 FUE JUEVES //
fn weekday_name(days: i64) -> &'static str {
    let index = (days + 4).rem_euclid(7) as usize;
    WEEKDAYS.get(index).copied().unwrap_or("")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ano_bisiesto_2024_02_29() {
        let days = days_from_civil(2024, 2, 29);
        assert_eq!(civil_from_days(days), (2024, 2, 29));
        assert_eq!(iso_from_days(days), "2024-02-29");
        assert_eq!(display_from_days(days), "Jueves 29 feb 2024");
    }

    #[test]
    fn cambio_de_ano_2024_12_31_a_2025_01_01() {
        let days = days_from_civil(2024, 12, 31);
        assert_eq!(civil_from_days(days + 1), (2025, 1, 1));
        assert_eq!(iso_from_days(days + 1), "2025-01-01");
    }

    #[test]
    fn cambio_de_mes_2024_01_31_a_2024_02_01() {
        let days = days_from_civil(2024, 1, 31);
        assert_eq!(civil_from_days(days + 1), (2024, 2, 1));
    }

    #[test]
    fn ano_no_bisiesto_2023_02_28() {
        let days = days_from_civil(2023, 2, 28);
        assert_eq!(civil_from_days(days), (2023, 2, 28));
        assert_eq!(civil_from_days(days + 1), (2023, 3, 1));
    }

    #[test]
    fn fecha_de_hoy_es_coherente_con_el_reloj_del_sistema() {
        let today = days_since_epoch();
        let (year, month, day) = civil_from_days(today);

        assert_eq!(days_from_civil(year, month, day), today);
        assert!((1..=12).contains(&month));
        assert!((1..=31).contains(&day));
        assert!(year >= 2024);
        assert_eq!(iso_to_days(&today_iso()), Some(today));
    }

    #[test]
    fn iso_invalida_no_revienta() {
        assert_eq!(iso_to_days("no-es-fecha"), None);
        assert_eq!(iso_to_days("2024-13-01"), None);
    }

    #[test]
    fn sumar_y_restar_dias_cruza_meses_y_anos() {
        assert_eq!(add_days("2024-02-28", 1), "2024-02-29");
        assert_eq!(add_days("2024-02-29", 1), "2024-03-01");
        assert_eq!(add_days("2024-12-31", 1), "2025-01-01");
        assert_eq!(add_days("2025-01-01", -1), "2024-12-31");
        assert_eq!(add_days("2024-03-31", -31), "2024-02-29");
        assert_eq!(add_days("no-es-fecha", 1), "no-es-fecha");
    }

    #[test]
    fn los_dias_entre_dos_fechas_incluyen_el_inicio_y_excluyen_el_fin() {
        assert_eq!(
            dates_between("2024-01-30", "2024-02-02"),
            ["2024-01-30", "2024-01-31", "2024-02-01"]
        );
        assert_eq!(
            dates_between("2024-12-30", "2025-01-02"),
            ["2024-12-30", "2024-12-31", "2025-01-01"]
        );
    }

    #[test]
    fn los_dias_entre_fechas_cruzan_meses_y_anos_completos() {
        let days = dates_between("2024-02-28", "2024-03-02");
        assert_eq!(days, ["2024-02-28", "2024-02-29", "2024-03-01"]);

        let year = dates_between("2024-12-01", "2025-01-01");
        assert_eq!(year.len(), 31);
        assert_eq!(year.first().map(String::as_str), Some("2024-12-01"));
        assert_eq!(year.last().map(String::as_str), Some("2024-12-31"));
    }

    #[test]
    fn un_rango_vacio_o_invalido_no_devuelve_dias() {
        assert!(dates_between("2026-11-14", "2026-11-14").is_empty());
        assert!(dates_between("2026-11-15", "2026-11-14").is_empty());
        assert!(dates_between("no-es-fecha", "2026-11-14").is_empty());
    }

    #[test]
    fn la_cabecera_corta_muestra_dia_numero_y_mes() {
        assert_eq!(short_display_from_iso("2026-11-14"), "Sáb 14 nov");
        assert_eq!(short_display_from_iso("2024-02-29"), "Jue 29 feb");
        assert_eq!(short_display_from_iso("1970-01-01"), "Jue 1 ene");
        assert_eq!(short_display_from_iso("no-es-fecha"), "no-es-fecha");
    }

    #[test]
    fn la_fecha_larga_incluye_dia_semana_mes_completo_y_ano() {
        assert_eq!(
            long_display_from_iso("2026-11-13"),
            "Viernes 13 de noviembre de 2026"
        );
        assert_eq!(
            long_display_from_iso("2026-11-14"),
            "Sábado 14 de noviembre de 2026"
        );
        assert_eq!(
            long_display_from_iso("2024-02-29"),
            "Jueves 29 de febrero de 2024"
        );
        assert_eq!(
            long_display_from_iso("2024-01-01"),
            "Lunes 1 de enero de 2024"
        );
    }

    #[test]
    fn una_fecha_larga_invalida_se_devuelve_tal_cual() {
        assert_eq!(long_display_from_iso("no-es-fecha"), "no-es-fecha");
        assert_eq!(long_display_from_iso("2024-13-01"), "2024-13-01");
    }
}
