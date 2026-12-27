use crate::core::{Data, Value};

pub fn parse(row: String, data: &mut Data) -> Result<(), String> {
    if row.is_empty() {
        return Err("row is empty".to_owned());
    }
    if row.starts_with("SET") {
        let trim_row = row
            .strip_prefix("SET ")
            .ok_or_else(|| "Ошибка команды SET".to_owned())?;
        set_parse(trim_row, data).map_err(|err| format!("error: {err}"))?;
    } else if row.starts_with("GET") {
        let trim_row = row
            .strip_prefix("GET ")
            .ok_or_else(|| "Ошибка команды GET".to_owned())?;
        get_parse(trim_row, &data).map_err(|err| format!("error: {err}"))?;
    }
    Ok(())
}

fn get_parse(row: &str, data: &Data) -> Result<String, String> {
    let res_parse: Vec<&str> = row.split_whitespace().collect();
    if res_parse.is_empty() {
        return Err("Parse data empty or len < 2".to_owned());
    }

    let val = data
        .get(res_parse[0])
        .map_err(|err| format!("ошибка получения GET:  {err}"))?;
    match val {
        Value::String(str) => Ok(str),
        Value::Array(_) => Err("некорректное значение".to_owned()),
    }
}

fn set_parse(row: &str, data: &mut Data) -> Result<(), String> {
    let res_parse: Vec<&str> = row.split_whitespace().collect();
    if res_parse.is_empty() || res_parse.len() < 2 {
        return Err("Parse data empty or len < 2".to_owned());
    }
    let value = Value::String(res_parse[1].to_owned());
    data.set(res_parse[0], value)
        .map_err(|err| format!("ошибка вставки SET: {err}"))?;
    Ok(())
}
