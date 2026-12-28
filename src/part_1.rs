use std::collections::HashMap;
use std::fs::read_to_string;

use crate::common::{
    AppError,
    Path,
    convert_to_paths
};




fn convert_to_tries(
    tries_data: &str,
) -> Result<Vec<HashMap<String, i32>>, AppError> {
    let mut tries = Vec::new();

    for row in tries_data.lines() {
        if row.trim().is_empty() {
            continue;
        }

        let mut data = HashMap::new();

        for pair in row
            .trim()
            .trim_start_matches('{')
            .trim_end_matches('}')
            .split(',')
        {
            let (key, value) = pair
                .split_once('=')
                .ok_or(AppError::InvalidPathFormat)?;

            let value = value
                .parse::<i32>()
                .map_err(|_| AppError::InvalidNumber(value.to_string()))?;

            data.insert(key.to_string(), value);
        }

        tries.push(data);
    }

    Ok(tries)
}


fn convert_data_to_maps() -> Result<
    (HashMap<String, Vec<Path>>, Vec<HashMap<String, i32>>),
    AppError,
> {
    let content = read_to_string("data.txt")?;

    let (path_data, tries_data) = content
        .split_once("\r\n\r\n")
        .or_else(|| content.split_once("\n\n"))
        .ok_or(AppError::MissingSeparator)?;

    Ok((
        convert_to_paths(path_data)?,
        convert_to_tries(tries_data)?,
    ))
}

pub fn is_a(
    x: i32,
    m: i32,
    a: i32,
    s: i32,
    pathes: &HashMap<String, Vec<Path>>,
    start_key: &str,
) -> Result<bool, AppError> {
    let paths = pathes
        .get(start_key)
        .ok_or_else(|| AppError::MissingWorkflow(start_key.to_string()))?;

    for path in paths {
        let matches = match &path.condition {
            Some(condition) => condition.evaluate(x, m, a, s),
            None => true,
        };

        if matches {
            return match path.next.as_str() {
                "A" => Ok(true),
                "R" => Ok(false),
                next => is_a(x, m, a, s, pathes, next),
            };
        }
    }

    Ok(false)
}

pub fn sum_1() -> Result<i32, AppError> {
    let (pathes, tries) = convert_data_to_maps()?;

    let mut total = 0;

    for data in &tries {
        let x = *data.get("x")
            .ok_or_else(|| AppError::MissingAttribute("x".to_string()))?;

        let m = *data.get("m")
            .ok_or_else(|| AppError::MissingAttribute("m".to_string()))?;

        let a = *data.get("a")
            .ok_or_else(|| AppError::MissingAttribute("a".to_string()))?;

        let s = *data.get("s")
            .ok_or_else(|| AppError::MissingAttribute("s".to_string()))?;

        if is_a(x, m, a, s, &pathes, "in")? {
            total += x + m + a + s;
        }
    }

    Ok(total)
}