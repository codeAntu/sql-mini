mod common;
use common::err;

#[test]
fn missing_table() {
    err("SELECT name FROM user", "table not found");
}

#[test]
fn missing_table_keeps_query_name() {
    err("SELECT name FROM user", "user");
}

#[test]
fn missing_table_products_typo() {
    err("SELECT name FROM product", "table not found");
}

#[test]
fn missing_select_column() {
    err("SELECT foo FROM users", "column not found");
}

#[test]
fn missing_select_column_keeps_name() {
    err("SELECT foo FROM users", "foo");
}

#[test]
fn missing_second_select_column() {
    err("SELECT name, foo FROM users", "column not found: foo");
}

#[test]
fn missing_where_column() {
    err("SELECT name FROM users WHERE foo > 1", "column not found");
}

#[test]
fn missing_where_column_keeps_name() {
    err("SELECT name FROM users WHERE foo > 1", "foo");
}

#[test]
fn missing_order_column() {
    err("SELECT name FROM users ORDER BY foo", "column not found");
}

#[test]
fn missing_order_column_keeps_name() {
    err("SELECT name FROM users ORDER BY foo", "foo");
}

#[test]
fn star_still_checks_where() {
    err("SELECT * FROM users WHERE foo > 1", "column not found");
}

#[test]
fn star_still_checks_order() {
    err("SELECT * FROM users ORDER BY foo", "column not found");
}

#[test]
fn missing_select_reported_before_where() {
    err("SELECT foo FROM users WHERE bar > 1", "foo");
}

#[test]
fn missing_where_still_checked_with_order() {
    err("SELECT name FROM users WHERE foo > 1 ORDER BY age", "foo");
}

#[test]
fn missing_order_still_checked_with_where() {
    err("SELECT name FROM users WHERE age > 1 ORDER BY foo", "foo");
}

#[test]
fn unknown_column_case_does_not_matter_if_real() {
    err("SELECT title FROM users", "column not found: title");
}
