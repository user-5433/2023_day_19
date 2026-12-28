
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

#[derive(PartialEq,Clone, Copy)]
enum Operator {
    Less,
    Greater,
}

#[derive(Clone, Copy)]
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



#[derive(Debug, Clone, Copy)]
struct Range {
    min: i32,
    max: i32,
}

#[derive(Debug, Clone, Copy)]
struct PartRange {
    x: Range,
    m: Range,
    a: Range,
    s: Range,
}


fn split_range(
    range: Range,
    operator: &Operator,
    value: i32,
) -> (Option<Range>, Option<Range>) {
    match operator {
        Operator::Less => {
            let matched = if range.min < value {
                Some(Range {
                    min: range.min,
                    max: range.max.min(value - 1),
                })
            } else {
                None
            };

            let unmatched = if range.max >= value {
                Some(Range {
                    min: range.min.max(value),
                    max: range.max,
                })
            } else {
                None
            };

            (matched, unmatched)
        }

        Operator::Greater => {
            let matched = if range.max > value {
                Some(Range {
                    min: range.min.max(value + 1),
                    max: range.max,
                })
            } else {
                None
            };

            let unmatched = if range.min <= value {
                Some(Range {
                    min: range.min,
                    max: range.max.min(value),
                })
            } else {
                None
            };

            (matched, unmatched)
        }
    }
}


fn split_part_range(
    ranges: PartRange,
    condition: &Condition,
) -> (Option<PartRange>, Option<PartRange>) {
    let (matched, unmatched) = match condition.attribute {
        Attribute::X => {
            split_range(ranges.x, &condition.operator, condition.value)
        }
        Attribute::M => {
            split_range(ranges.m, &condition.operator, condition.value)
        }
        Attribute::A => {
            split_range(ranges.a, &condition.operator, condition.value)
        }
        Attribute::S => {
            split_range(ranges.s, &condition.operator, condition.value)
        }
    };

    let update_range = |range: Range| {
        let mut result = ranges;

        match condition.attribute {
            Attribute::X => result.x = range,
            Attribute::M => result.m = range,
            Attribute::A => result.a = range,
            Attribute::S => result.s = range,
        }

        result
    };

    (
        matched.map(update_range),
        unmatched.map(update_range),
    )
}


fn count_combinations(ranges: PartRange) -> i64 {
    let x = (ranges.x.max - ranges.x.min + 1) as i64;
    let m = (ranges.m.max - ranges.m.min + 1) as i64;
    let a = (ranges.a.max - ranges.a.min + 1) as i64;
    let s = (ranges.s.max - ranges.s.min + 1) as i64;

    x * m * a * s
}


fn count_destination(
    pathes: &HashMap<String, Vec<Path>>,
    destination: &str,
    ranges: PartRange,
) -> Result<i64, AppError> {
    match destination {
        "A" => Ok(count_combinations(ranges)),
        "R" => Ok(0),
        next => count_accepted(pathes, next, ranges),
    }
}

fn count_accepted(
    pathes: &HashMap<String, Vec<Path>>,
    start_key: &str,
    ranges: PartRange,
) -> Result<i64, AppError> {
    let paths = pathes
        .get(start_key)
        .ok_or_else(|| AppError::MissingWorkflow(start_key.to_string()))?;

    let mut total = 0;
    let mut remaining = Some(ranges);

    for path in paths {
        let Some(current_ranges) = remaining else {
            break;
        };

        match &path.condition {
            Some(condition) => {
                let (matched, unmatched) =
                    split_part_range(current_ranges, condition);

                if let Some(matched_ranges) = matched {
                    total += count_destination(
                        pathes,
                        &path.next,
                        matched_ranges,
                    )?;
                }

                remaining = unmatched;
            }

            None => {
                total += count_destination(
                    pathes,
                    &path.next,
                    current_ranges,
                )?;

                return Ok(total);
            }
        }
    }

    Ok(total)
}


fn sum_2() -> Result<i64, AppError> {
    let content = fs::read_to_string("data.txt")?;

    let (path_data, _) = content
        .split_once("\r\n\r\n")
        .or_else(|| content.split_once("\n\n"))
        .ok_or(AppError::MissingSeparator)?;

    let pathes = convert_to_paths(path_data)?;

    let initial = PartRange {
        x: Range { min: 1, max: 4000 },
        m: Range { min: 1, max: 4000 },
        a: Range { min: 1, max: 4000 },
        s: Range { min: 1, max: 4000 },
    };

    count_accepted(&pathes, "in", initial)
}


fn main() {
    match sum_1() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
    match sum_2() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}
