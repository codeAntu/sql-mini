mod common;
use common::{err, fails};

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

#[test]
fn empty_query() {
    fails("");
}

#[test]
fn whitespace_only() {
    fails("  \t\n  ");
}

#[test]
fn missing_select() {
    fails("FROM users");
}

#[test]
fn select_only() {
    fails("SELECT");
}

#[test]
fn empty_select() {
    fails("SELECT FROM users");
}

#[test]
fn trailing_comma() {
    fails("SELECT name, FROM users");
}

#[test]
fn leading_comma() {
    fails("SELECT , name FROM users");
}

#[test]
fn double_comma() {
    fails("SELECT name,, age FROM users");
}

#[test]
fn star_then_column() {
    fails("SELECT *, name FROM users");
}

#[test]
fn missing_from() {
    fails("SELECT name users");
}

#[test]
fn missing_table_name() {
    fails("SELECT * FROM");
}

#[test]
fn table_is_keyword() {
    fails("SELECT name FROM FROM");
}

#[test]
fn reserved_word_as_column() {
    fails("SELECT order FROM users");
}

#[test]
fn where_only() {
    fails("SELECT name FROM users WHERE");
}

#[test]
fn incomplete_where() {
    fails("SELECT name FROM users WHERE age >");
}

#[test]
fn where_missing_operator() {
    fails("SELECT name FROM users WHERE age 30");
}

#[test]
fn where_identifier_value() {
    fails("SELECT name FROM users WHERE age > other");
}

#[test]
fn order_without_by() {
    fails("SELECT name FROM users ORDER age");
}

#[test]
fn order_without_column() {
    fails("SELECT name FROM users ORDER BY");
}

#[test]
fn order_before_where() {
    fails("SELECT name FROM users ORDER BY age WHERE age > 1");
}

#[test]
fn double_where() {
    fails("SELECT name FROM users WHERE age > 30 WHERE id = 1");
}

#[test]
fn double_order_by() {
    fails("SELECT name FROM users ORDER BY age ORDER BY name");
}

#[test]
fn trailing_junk() {
    fails("SELECT name FROM users extra");
}

#[test]
fn and_not_supported() {
    fails("SELECT name FROM users WHERE age > 30 AND id = 1");
}

#[test]
fn bang_without_equal() {
    err("SELECT name FROM users WHERE age ! 1", "UnexpectedChar");
}

#[test]
fn unterminated_string() {
    err("SELECT name FROM users WHERE name = 'Ada", "UnterminatedString");
}

#[test]
fn unterminated_double_quote() {
    err(
        r#"SELECT name FROM users WHERE name = "Ada"#,
        "UnterminatedString",
    );
}
