use serde::{Deserialize, Serialize};

use crate::modules::parser::LogRecord;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Query {
    pub filters: Vec<Predicate>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Predicate {
    pub field: String,
    pub op: Op,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Op {
    Eq,
    Ne,
    Gt,
    Gte,
    Lt,
    Lte,
    Contains,
}

impl Query {
    pub fn parse(input: &str) -> Self {
        let mut filters = Vec::new();
        for clause in input.split(" and ") {
            let clause = clause.trim();
            if clause.is_empty() {
                continue;
            }
            for (token, op) in [
                (">=", Op::Gte),
                ("<=", Op::Lte),
                ("!=", Op::Ne),
                ("=", Op::Eq),
                (">", Op::Gt),
                ("<", Op::Lt),
                ("~", Op::Contains),
            ] {
                if let Some((field, value)) = clause.split_once(token) {
                    filters.push(Predicate {
                        field: field.trim().to_string(),
                        op,
                        value: value
                            .trim()
                            .trim_matches('\'')
                            .trim_matches('"')
                            .to_string(),
                    });
                    break;
                }
            }
        }
        Self { filters }
    }

    pub fn matches(&self, record: &LogRecord) -> bool {
        self.filters.iter().all(|p| p.matches(record))
    }
}

impl Predicate {
    fn matches(&self, record: &LogRecord) -> bool {
        let raw = record.fields.get(&self.field);
        let Some(raw) = raw else {
            return false;
        };

        match self.op {
            Op::Contains => raw
                .as_str()
                .map(|s| s.contains(&self.value))
                .unwrap_or(false),
            Op::Eq => compare_eq(raw, &self.value),
            Op::Ne => !compare_eq(raw, &self.value),
            Op::Gt => compare_num(raw, &self.value, |a, b| a > b),
            Op::Gte => compare_num(raw, &self.value, |a, b| a >= b),
            Op::Lt => compare_num(raw, &self.value, |a, b| a < b),
            Op::Lte => compare_num(raw, &self.value, |a, b| a <= b),
        }
    }
}

fn compare_eq(raw: &serde_json::Value, expected: &str) -> bool {
    raw.as_str()
        .map(|s| s == expected)
        .unwrap_or_else(|| raw.to_string().trim_matches('"') == expected)
}

fn compare_num(raw: &serde_json::Value, expected: &str, cmp: impl Fn(f64, f64) -> bool) -> bool {
    let left = raw.as_f64().or_else(|| raw.as_str()?.parse::<f64>().ok());
    let right = expected.parse::<f64>().ok();
    match (left, right) {
        (Some(a), Some(b)) => cmp(a, b),
        _ => false,
    }
}
