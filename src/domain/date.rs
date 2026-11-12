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

//MAYUSCULAS// CONVIERTE DÍAS DESDE EPOCH A UNA FECHA ISO "AAAA-MM-DD" //
pub fn iso_from_days(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    format!("{year:04}-{month:02}-{day:02}")
}

//MAYUSCULAS// FECHA LEGIBLE A PARTIR DE LOS DÍAS DESDE EPOCH //
pub fn display_from_days(days: i64) -> String {
    let (year, month, day) = civil_from_days(days);
    let month_name = MONTHS
        .get((month as usize).saturating_sub(1))
        .copied()
        .unwrap_or("");
    format!("{} {day} {month_name} {year}", weekday_name(days))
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
}
