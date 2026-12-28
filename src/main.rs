
use std::collections::HashMap;
use std::fs;
use thiserror::Error;


#[derive(Debug, Error)]
enum AppError {
    #[error("Invalid path format")]
    InvalidPathFormat,

    #[error("Unknown attribute: {0}")]
    InvalidAttribute(char),

    #[error("Unknown operator: {0}")]
    InvalidOperator(char),

    #[error("Invalid number: {0}")]
    InvalidNumber(String),

    #[error("Missing attribute: {0}")]
    MissingAttribute(String),

    #[error("Missing workflow: {0}")]
    MissingWorkflow(String),

    #[error("Could not find separator between paths and tries")]
    MissingSeparator,

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}


struct Path {
    condition: Option<Condition>,
    next: String,
}

enum Operator {
    Less,
    Greater,
}

enum Attribute {
    X,
    M,
    A,
    S,
}

struct Condition {
    attribute: Attribute,
    operator: Operator,
    value: i32,
}


impl Attribute {
    fn from_char(c: char) -> Result<Self, AppError> {
        match c {
            'x' => Ok(Attribute::X),
            'm' => Ok(Attribute::M),
            'a' => Ok(Attribute::A),
            's' => Ok(Attribute::S),
            _ => Err(AppError::InvalidAttribute(c)),
        }
    }

    fn get_value(&self, x: i32, m: i32, a: i32, s: i32) -> i32 {
        match self {
            Attribute::X => x,
            Attribute::M => m,
            Attribute::A => a,
            Attribute::S => s,
        }
    }
}


impl Condition {
    fn evaluate(&self, x: i32, m: i32, a: i32, s: i32) -> bool {
        let current = self.attribute.get_value(x, m, a, s);

        match self.operator {
            Operator::Less => current < self.value,
            Operator::Greater => current > self.value,
        }
    }
}


fn convert_to_paths(
    path_data: &str,
) -> Result<HashMap<String, Vec<Path>>, AppError> {
    let mut paths = HashMap::new();

    for row in path_data.lines() {
        if row.trim().is_empty() {
            continue;
        }

        let (key, others) = row
            .split_once('{')
            .ok_or(AppError::InvalidPathFormat)?;

        let others = others
            .strip_suffix('}')
            .ok_or(AppError::InvalidPathFormat)?;

        let mut row_paths = Vec::new();

        for part in others.split(',') {
            if let Some((condition, dest)) = part.split_once(':') {
                let mut chars = condition.chars();

                let attribute = Attribute::from_char(
                    chars.next().ok_or(AppError::InvalidPathFormat)?
                )?;

                let operator_char = chars
                    .next()
                    .ok_or(AppError::InvalidPathFormat)?;

                let operator = match operator_char {
                    '<' => Operator::Less,
                    '>' => Operator::Greater,
                    c => return Err(AppError::InvalidOperator(c)),
                };

                let value_str = chars.as_str();

                let value = value_str
                    .parse::<i32>()
                    .map_err(|_| AppError::InvalidNumber(value_str.to_string()))?;

                row_paths.push(Path {
                    condition: Some(Condition {
                        attribute,
                        operator,
                        value,
                    }),
                    next: dest.to_string(),
                });
            } else {
                row_paths.push(Path {
                    condition: None,
                    next: part.to_string(),
                });
            }
        }

        paths.insert(key.to_string(), row_paths);
    }

    Ok(paths)
}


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
    let content = fs::read_to_string("data.txt")?;

    let (path_data, tries_data) = content
        .split_once("\r\n\r\n")
        .or_else(|| content.split_once("\n\n"))
        .ok_or(AppError::MissingSeparator)?;

    Ok((
        convert_to_paths(path_data)?,
        convert_to_tries(tries_data)?,
    ))
}


fn is_a(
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


fn sum_1() -> Result<i32, AppError> {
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

fn main() {
    match sum_1() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}
