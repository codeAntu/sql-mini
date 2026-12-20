use crate::{Condition, Operator, Projection, Query, Value};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;


#[derive(Debug, PartialEq)]
pub struct QueryResult {
    pub columns: Vec<String>,
    pub rows: Vec<Vec<String>>,
}


pub fn table_path(name: &str) -> PathBuf {
    let name = name.to_ascii_lowercase();
    let file = if name.ends_with(".csv") {
        name
    } else {
        format!("{name}.csv")
    };
    PathBuf::from("tables").join(file)
}

pub fn table_exists(name: &str) -> bool {
    table_path(name).is_file()
}

pub fn execute_query(query: &Query) -> Result<QueryResult, String> {
    let (text, column_index) = validate_query(query)?;

    println!("text:\n{text}");
    println!("column index: {column_index:#?}");
    println!("position of age: {:?}", column_index.get("age"));

    let mut rows: Vec<&str> = text.lines().skip(1).collect();

    if let Some(condition) = &query.filter {
        rows = apply_filter(rows, condition, &column_index);
        println!("filtered rows: {rows:#?}");
    }

    if let Some(order_by) = &query.order_by {
        apply_order_by(&mut rows, order_by, &column_index);
        println!("ordered rows: {rows:#?}");
    }

   

    let rows = apply_projection(rows, &query.select, &column_index);

    let columns: Vec<String> = match &query.select {
        Projection::All => text
            .lines()
            .next()
            .unwrap_or("")
            .split(',')
            .map(|c| c.trim().to_string())
            .collect(),
        Projection::Columns(columns) => columns.clone(),
    };

    Ok(QueryResult { columns, rows })
}

fn apply_projection(
    rows: Vec<&str>,
    projection: &Projection,
    column_index: &HashMap<String, usize>,
) -> Vec<Vec<String>> {
    match projection {
        Projection::All => rows
            .into_iter()
            .map(|row| row.split(',').map(|c| c.trim().to_string()).collect())
            .collect(),
        Projection::Columns(columns) => {
            let positions: Vec<usize> = columns
                .iter()
                .map(|column| column_index[&column.to_ascii_lowercase()])
                .collect();

            rows.into_iter()
                .map(|row| {
                    let cells: Vec<&str> = row.split(',').collect();
                    positions
                        .iter()
                        .map(|&position| {
                            cells.get(position).copied().unwrap_or("").trim().to_string()
                        })
                        .collect()
                })
                .collect()
        }
    }
}

fn apply_order_by(rows: &mut [&str], order_by: &str, column_index: &HashMap<String, usize>) {
    let pos = column_index[&order_by.to_ascii_lowercase()];

    let cell = |line: &str| line.split(',').nth(pos).unwrap_or("").trim().to_string();
    rows.sort_by(|a, b| {
        let (a, b) = (cell(a), cell(b));
        match (a.parse::<f64>(), b.parse::<f64>()) {
            (Ok(a), Ok(b)) => a.total_cmp(&b),
            _ => a.cmp(&b),
        }
    });
}

fn apply_filter<'a>(
    rows: Vec<&'a str>,
    condition: &Condition,
    column_index: &HashMap<String, usize>,
) -> Vec<&'a str> {
    let pos = *column_index
        .get(&condition.column.to_ascii_lowercase())
        .unwrap();

    let rows = rows.into_iter();

    match &condition.value {
        Value::Number(value) => rows
            .filter(|line| {
                let column_value = line.split(',').nth(pos).unwrap_or("").trim();
                match column_value.parse::<f64>() {
                    Ok(column_value) => compare(&condition.op, column_value, *value),
                    Err(_) => false,
                }
            })
            .collect(),
        Value::StringLit(value) => rows
            .filter(|line| {
                let column_value = line.split(',').nth(pos).unwrap_or("").trim();
                compare(&condition.op, column_value, value.as_str())
            })
            .collect(),
    }
}

fn compare<T: PartialOrd>(op: &Operator, left: T, right: T) -> bool {
    match op {
        Operator::Equal => left == right,
        Operator::NotEqual => left != right,
        Operator::GreaterThan => left > right,
        Operator::GreaterOrEqual => left >= right,
        Operator::LessThan => left < right,
        Operator::LessOrEqual => left <= right,
    }
}

fn validate_query(query: &Query) -> Result<(String, HashMap<String, usize>), String> {
    if !table_exists(&query.table) {
        return Err(format!("table not found: {}", query.table));
    }

    let text = fs::read_to_string(table_path(&query.table))
        .map_err(|e| format!("failed to read table file: {e}"))?;
    let column_index = read_column_index(&text)?;

    match &query.select {
        Projection::All => {}
        Projection::Columns(columns) => {
            for column in columns {
                require_column(&column_index, column)?;
            }
        }
    }

    if let Some(condition) = &query.filter {
        require_column(&column_index, &condition.column)?;
    }

    if let Some(order_by) = &query.order_by {
        require_column(&column_index, order_by)?;
    }

    Ok((text, column_index))
}

fn read_column_index(text: &str) -> Result<HashMap<String, usize>, String> {
    let header = text.lines().next().ok_or("empty table file")?;
    let column_index = header
        .split(',')
        .enumerate()
        .map(|(i, name)| (name.trim().to_ascii_lowercase(), i))
        .collect();
    Ok(column_index)
}

fn require_column(column_index: &HashMap<String, usize>, name: &str) -> Result<(), String> {
    if column_index.contains_key(&name.to_ascii_lowercase()) {
        Ok(())
    } else {
        Err(format!("column not found: {name}"))
    }
}
