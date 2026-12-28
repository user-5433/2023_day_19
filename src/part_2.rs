use std::collections::HashMap;
use std::fs::read_to_string;

use crate::common::{
    AppError,
    Attribute,
    Condition,
    Operator,
    Path,
    convert_to_paths,
};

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


pub fn sum_2() -> Result<i64, AppError> {
    let content = read_to_string("data.txt")?;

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