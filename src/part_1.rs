
use std::collections::HashMap;
use std::fs::read_to_string;

use crate::common::{
    AppError,
    Path,
    convert_to_paths,
};


fn convert_to_tries(
    tries_data: &str,
) -> Result<Vec<HashMap<String, i32>>, AppError> {
    let mut tries = Vec::new();

    for row in tries_data.lines() {
        let row = row.trim();

        if row.is_empty() {
            continue;
        }

        let row = row
            .strip_prefix('{')
            .and_then(|row| row.strip_suffix('}'))
            .ok_or(AppError::InvalidPathFormat)?;

        let mut data = HashMap::new();

        for pair in row.split(',') {
            let (key, value) = pair
                .trim()
                .split_once('=')
                .ok_or(AppError::InvalidPathFormat)?;

            let value = value
                .trim()
                .parse::<i32>()
                .map_err(|_| {
                    AppError::InvalidNumber(value.trim().to_string())
                })?;

            data.insert(key.trim().to_string(), value);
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
    paths: &HashMap<String, Vec<Path>>,
    start_key: &str,
) -> Result<bool, AppError> {
    let workflow = paths
        .get(start_key)
        .ok_or_else(|| {
            AppError::MissingWorkflow(start_key.to_string())
        })?;

    for path in workflow {
        let matches = match &path.condition {
            Some(condition) => condition.evaluate(x, m, a, s),
            None => true,
        };

        if matches {
            return match path.next.as_str() {
                "A" => Ok(true),
                "R" => Ok(false),
                next => is_a(x, m, a, s, paths, next),
            };
        }
    }

    Ok(false)
}


pub fn sum_1() -> Result<i32, AppError> {
    let (paths, tries) = convert_data_to_maps()?;

    let mut total: i32 = 0;

    for data in &tries {
        let x = *data
            .get("x")
            .ok_or(AppError::MissingAttribute("x"))?;

        let m = *data
            .get("m")
            .ok_or(AppError::MissingAttribute("m"))?;

        let a = *data
            .get("a")
            .ok_or(AppError::MissingAttribute("a"))?;

        let s = *data
            .get("s")
            .ok_or(AppError::MissingAttribute("s"))?;

        if is_a(x, m, a, s, &paths, "in")? {
            let rating = x
                .checked_add(m)
                .and_then(|v| v.checked_add(a))
                .and_then(|v| v.checked_add(s))
                .ok_or(AppError::Overflow)?;

            total = total
                .checked_add(rating)
                .ok_or(AppError::Overflow)?;
        }
    }

    Ok(total)
}
