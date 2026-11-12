//MAYUSCULAS// ARRAYS JSON DE TEXTO SIN DEPENDENCIAS EXTERNAS //

use super::DataError;

//MAYUSCULAS// CODIFICA UNA LISTA DE NOMBRES COMO ARRAY JSON DE CADENAS //
pub fn encode(values: &[String]) -> String {
    let mut encoded = String::from("[");
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            encoded.push(',');
        }
        encode_string(value, &mut encoded);
    }
    encoded.push(']');
    encoded
}

//MAYUSCULAS// DECODIFICA UN ARRAY JSON DE CADENAS EN UNA LISTA DE NOMBRES //
pub fn decode(raw: &str) -> Result<Vec<String>, DataError> {
    let mut characters = raw.trim().chars().peekable();
    let mut values = Vec::new();

    match characters.next() {
        Some('[') => {}
        _ => return Err(invalid("se esperaba '[' al inicio")),
    }

    loop {
        match characters.next() {
            Some(']') => break,
            Some('"') => values.push(decode_string(&mut characters)?),
            Some(character) if character.is_whitespace() => continue,
            Some(character) => return Err(invalid(&format!("carácter inesperado '{character}'"))),
            None => return Err(invalid("array sin cerrar")),
        }

        loop {
            match characters.next() {
                Some(',') => break,
                Some(']') => return Ok(values),
                Some(character) if character.is_whitespace() => continue,
                Some(character) => {
                    return Err(invalid(&format!("separador inesperado '{character}'")));
                }
                None => return Err(invalid("array sin cerrar")),
            }
        }
    }

    Ok(values)
}

//MAYUSCULAS// ESCAPA UNA CADENA Y LA AÑADE ENTRE COMILLAS //
fn encode_string(value: &str, encoded: &mut String) {
    encoded.push('"');
    for character in value.chars() {
        match character {
            '"' => encoded.push_str("\\\""),
            '\\' => encoded.push_str("\\\\"),
            '\n' => encoded.push_str("\\n"),
            '\r' => encoded.push_str("\\r"),
            '\t' => encoded.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                encoded.push_str(&format!("\\u{:04x}", control as u32));
            }
            printable => encoded.push(printable),
        }
    }
    encoded.push('"');
}

//MAYUSCULAS// LEE UNA CADENA ESCAPADA HASTA SU COMILLA DE CIERRE //
fn decode_string<I>(characters: &mut std::iter::Peekable<I>) -> Result<String, DataError>
where
    I: Iterator<Item = char>,
{
    let mut value = String::new();

    loop {
        match characters.next() {
            Some('"') => return Ok(value),
            Some('\\') => match characters.next() {
                Some('"') => value.push('"'),
                Some('\\') => value.push('\\'),
                Some('n') => value.push('\n'),
                Some('r') => value.push('\r'),
                Some('t') => value.push('\t'),
                Some('u') => value.push(decode_unicode_escape(characters)?),
                Some(other) => return Err(invalid(&format!("escape desconocido '\\{other}'"))),
                None => return Err(invalid("escape incompleto")),
            },
            Some(character) => value.push(character),
            None => return Err(invalid("cadena sin cerrar")),
        }
    }
}

//MAYUSCULAS// CONVIERTE UN ESCAPE \\uXXXX EN SU CARÁCTER CORRESPONDIENTE //
fn decode_unicode_escape<I>(characters: &mut std::iter::Peekable<I>) -> Result<char, DataError>
where
    I: Iterator<Item = char>,
{
    let mut code = String::new();
    for _ in 0..4 {
        match characters.next() {
            Some(character) => code.push(character),
            None => return Err(invalid("escape unicode incompleto")),
        }
    }

    let parsed = u32::from_str_radix(&code, 16).map_err(|_| invalid("escape unicode inválido"))?;
    char::from_u32(parsed).ok_or_else(|| invalid("punto de código inválido"))
}

//MAYUSCULAS// CONSTRUYE UN ERROR DE JSON CON SU DETALLE //
fn invalid(detail: &str) -> DataError {
    DataError::Json(detail.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_de_nombres_simples() {
        let names = vec!["Comida 1".to_string(), "Merienda".to_string()];
        let encoded = encode(&names);
        assert_eq!(encoded, r#"["Comida 1","Merienda"]"#);
        assert_eq!(decode(&encoded).expect("json válido"), names);
    }

    #[test]
    fn roundtrip_con_comillas_barras_y_saltos() {
        let names = vec![
            "Di \"especial\"".to_string(),
            "a\\b".to_string(),
            "linea\nnueva".to_string(),
        ];
        let encoded = encode(&names);
        assert_eq!(decode(&encoded).expect("json válido"), names);
    }

    #[test]
    fn lista_vacia_y_espacios() {
        assert_eq!(decode("[]").expect("json válido"), Vec::<String>::new());
        assert_eq!(
            decode(" [ \"a\" , \"b\" ] ").expect("json válido"),
            vec!["a", "b"]
        );
    }

    #[test]
    fn entradas_invalidas_devuelven_error() {
        assert!(decode("no-json").is_err());
        assert!(decode("[\"sin cerrar\"").is_err());
        assert!(decode("[\"a\" \"b\"]").is_err());
    }
}
