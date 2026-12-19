use sql_mini::{parse_condition, tokenize_query, Condition, Keyword, Operator, Token, Value};

fn parse(s: &str) -> Result<Condition, String> {
    let mut tokens = tokenize_query(s).unwrap().into_iter().peekable();
    parse_condition(&mut tokens)
}

fn ok(s: &str, column: &str, op: Operator, value: Value) {
    assert_eq!(
        parse(s).unwrap(),
        Condition {
            column: column.into(),
            op,
            value,
        }
    );
}

#[test]
fn greater_than_number() {
    ok("age > 30", "age", Operator::GreaterThan, Value::Number(30.0));
}

#[test]
fn greater_or_equal() {
    ok("age >= 30", "age", Operator::GreaterOrEqual, Value::Number(30.0));
}

#[test]
fn less_than_number() {
    ok("age < 18", "age", Operator::LessThan, Value::Number(18.0));
}

#[test]
fn less_or_equal() {
    ok("age <= 18", "age", Operator::LessOrEqual, Value::Number(18.0));
}

#[test]
fn equal_number() {
    ok("age = 25", "age", Operator::Equal, Value::Number(25.0));
}

#[test]
fn not_equal_number() {
    ok("age != 0", "age", Operator::NotEqual, Value::Number(0.0));
}

#[test]
fn equal_string_single_quotes() {
    ok(
        "name = 'Ada'",
        "name",
        Operator::Equal,
        Value::StringLit("Ada".into()),
    );
}

#[test]
fn not_equal_string() {
    ok(
        "name != 'guest'",
        "name",
        Operator::NotEqual,
        Value::StringLit("guest".into()),
    );
}

#[test]
fn equal_string_double_quotes() {
    ok(
        r#"title = "Notebook""#,
        "title",
        Operator::Equal,
        Value::StringLit("Notebook".into()),
    );
}

#[test]
fn string_with_spaces() {
    ok(
        "name = 'Ada Lovelace'",
        "name",
        Operator::Equal,
        Value::StringLit("Ada Lovelace".into()),
    );
}

#[test]
fn empty_string_value() {
    ok(
        "name = ''",
        "name",
        Operator::Equal,
        Value::StringLit("".into()),
    );
}

#[test]
fn float_value() {
    ok("price > 9.5", "price", Operator::GreaterThan, Value::Number(9.5));
}

#[test]
fn no_spaces() {
    ok("age>30", "age", Operator::GreaterThan, Value::Number(30.0));
}

#[test]
fn equal_no_spaces() {
    ok("age=25", "age", Operator::Equal, Value::Number(25.0));
}

#[test]
fn not_equal_no_spaces() {
    ok("age!=0", "age", Operator::NotEqual, Value::Number(0.0));
}

#[test]
fn identifier_case_kept() {
    ok("Age > 30", "Age", Operator::GreaterThan, Value::Number(30.0));
}

#[test]
fn leftover_order_by_stays() {
    let mut tokens = tokenize_query("age > 30 ORDER BY age")
        .unwrap()
        .into_iter()
        .peekable();
    parse_condition(&mut tokens).unwrap();
    assert_eq!(tokens.next(), Some(Token::Keyword(Keyword::Order)));
}

#[test]
fn leftover_by_stays() {
    let mut tokens = tokenize_query("name = 'Ada'")
        .unwrap()
        .into_iter()
        .peekable();
    parse_condition(&mut tokens).unwrap();
    assert_eq!(tokens.next(), None);
}

#[test]
fn missing_value() {
    assert!(parse("age >").is_err());
}

#[test]
fn missing_operator() {
    assert!(parse("age 30").is_err());
}

#[test]
fn empty_input() {
    assert!(parse("").is_err());
}

#[test]
fn value_without_column() {
    assert!(parse("> 30").is_err());
}

#[test]
fn column_only() {
    assert!(parse("age").is_err());
}

#[test]
fn number_as_column() {
    assert!(parse("30 > 10").is_err());
}

#[test]
fn identifier_as_value() {
    assert!(parse("age > other").is_err());
}

#[test]
fn where_keyword_is_not_a_column() {
    assert!(parse("WHERE age > 30").is_err());
}
