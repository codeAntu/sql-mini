use sql_mini::{execute_query, parse_query, tokenize_query};

fn run(sql: &str) -> Result<(), String> {
    let query = parse_query(tokenize_query(sql).map_err(|e| format!("{e:?}"))?)?;
    execute_query(&query)
}

#[test]
fn star_ok() {
    assert!(run("SELECT * FROM users").is_ok());
}

#[test]
fn valid_columns_ok() {
    assert!(run("SELECT name, age FROM users WHERE age > 30 ORDER BY age").is_ok());
}

#[test]
fn column_case_insensitive() {
    assert!(run("SELECT Name, AGE FROM Users WHERE Age > 30 ORDER BY Age").is_ok());
}

#[test]
fn missing_table() {
    let err = run("SELECT name FROM user").unwrap_err();
    assert!(err.contains("table not found"), "{err}");
}

#[test]
fn missing_select_column() {
    let err = run("SELECT foo FROM users").unwrap_err();
    assert!(err.contains("column not found"), "{err}");
}

#[test]
fn missing_where_column() {
    let err = run("SELECT name FROM users WHERE foo > 1").unwrap_err();
    assert!(err.contains("column not found"), "{err}");
}

#[test]
fn missing_order_column() {
    let err = run("SELECT name FROM users ORDER BY foo").unwrap_err();
    assert!(err.contains("column not found"), "{err}");
}

#[test]
fn star_still_checks_where() {
    let err = run("SELECT * FROM users WHERE foo > 1").unwrap_err();
    assert!(err.contains("column not found"), "{err}");
}
