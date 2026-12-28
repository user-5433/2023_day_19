
use std::collections::HashMap;
use std::str::FromStr;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Invalid path format")]
    InvalidPathFormat,

    #[error("Unknown attribute: {0}")]
    InvalidAttribute(char),

    #[error("Unknown operator: {0}")]
    InvalidOperator(char),

    #[error("Invalid number: {0}")]
    InvalidNumber(String),

    #[error("Missing attribute: {0}")]
    MissingAttribute(&'static str),

    #[error("Missing workflow: {0}")]
    MissingWorkflow(String),

    #[error("Could not find separator between paths and tries")]
    MissingSeparator,

    #[error("Integer overflow")]
    Overflow,

    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
}

pub struct Path {
    pub condition: Option<Condition>,
    pub next: String,
}

#[derive(Clone, Copy)]
pub enum Operator {
    Less,
    Greater,
}

#[derive(Clone, Copy)]
pub enum Attribute {
    X,
    M,
    A,
    S,
}

pub struct Condition {
    pub attribute: Attribute,
    pub operator: Operator,
    pub value: i32,
}


impl FromStr for Operator {
    type Err = AppError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "<" => Ok(Operator::Less),
            ">" => Ok(Operator::Greater),
            _ => Err(AppError::InvalidOperator(
                s.chars().next().unwrap_or('?'),
            )),
        }
    }
}


impl Attribute {
    pub fn from_char(c: char) -> Result<Self, AppError> {
        match c {
            'x' => Ok(Attribute::X),
            'm' => Ok(Attribute::M),
            'a' => Ok(Attribute::A),
            's' => Ok(Attribute::S),
            _ => Err(AppError::InvalidAttribute(c)),
        }
    }

    pub fn get_value(
        &self,
        x: i32,
        m: i32,
        a: i32,
        s: i32,
    ) -> i32 {
        match self {
            Attribute::X => x,
            Attribute::M => m,
            Attribute::A => a,
            Attribute::S => s,
        }
    }
}


impl Condition {
    pub fn evaluate(
        &self,
        x: i32,
        m: i32,
        a: i32,
        s: i32,
    ) -> bool {
        let current = self.attribute.get_value(x, m, a, s);

        match self.operator {
            Operator::Less => current < self.value,
            Operator::Greater => current > self.value,
        }
    }
}


pub fn convert_to_paths(
    path_data: &str,
) -> Result<HashMap<String, Vec<Path>>, AppError> {
    let mut paths = HashMap::new();

    for row in path_data.lines() {
        let row = row.trim();

        if row.is_empty() {
            continue;
        }

        let (key, others) = row
            .split_once('{')
            .ok_or(AppError::InvalidPathFormat)?;

        let key = key.trim();

        let others = others
            .strip_suffix('}')
            .ok_or(AppError::InvalidPathFormat)?;

        let mut row_paths = Vec::new();

        for part in others.split(',') {
            let part = part.trim();

            if let Some((condition, dest)) = part.split_once(':') {
                let mut chars = condition.chars();

                let attribute = Attribute::from_char(
                    chars.next().ok_or(AppError::InvalidPathFormat)?,
                )?;

                let operator_char = chars
                    .next()
                    .ok_or(AppError::InvalidPathFormat)?;

                let operator = operator_char
                    .to_string()
                    .parse::<Operator>()?;

                let value_str = chars.as_str();

                let value = value_str
                    .parse::<i32>()
                    .map_err(|_| {
                        AppError::InvalidNumber(value_str.to_string())
                    })?;

                row_paths.push(Path {
                    condition: Some(Condition {
                        attribute,
                        operator,
                        value,
                    }),
                    next: dest.trim().to_string(),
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
