use sql_mini::{
    parse_query, tokenize_query, Condition, Operator, Projection, Query, Value,
};

fn parse(sql: &str) -> Result<Query, String> {
    parse_query(tokenize_query(sql).map_err(|e| format!("{e:?}"))?)
}

fn ok(sql: &str, expected: Query) {
    assert_eq!(parse(sql).unwrap(), expected, "query: {sql}");
}

fn err(sql: &str) {
    assert!(parse(sql).is_err(), "expected error for: {sql}");
}

fn cols(names: &[&str]) -> Projection {
    Projection::Columns(names.iter().map(|s| (*s).to_string()).collect())
}

fn q(
    select: Projection,
    table: &str,
    filter: Option<Condition>,
    order_by: Option<&str>,
) -> Query {
    Query {
        select,
        table: table.into(),
        filter,
        order_by: order_by.map(str::to_string),
    }
}

fn cond(column: &str, op: Operator, value: Value) -> Option<Condition> {
    Some(Condition {
        column: column.into(),
        op,
        value,
    })
}

fn num(n: f64) -> Value {
    Value::Number(n)
}

fn text(s: &str) -> Value {
    Value::StringLit(s.into())
}

// --- happy path: SELECT list / FROM ---

#[test]
fn star_from_table() {
    ok("SELECT * FROM user", q(Projection::All, "user", None, None));
}

#[test]
fn star_glued() {
    ok("SELECT*FROM user", q(Projection::All, "user", None, None));
}

#[test]
fn one_column() {
    ok(
        "SELECT name FROM user",
        q(cols(&["name"]), "user", None, None),
    );
}

#[test]
fn two_columns() {
    ok(
        "SELECT name, age FROM user",
        q(cols(&["name", "age"]), "user", None, None),
    );
}

#[test]
fn three_columns() {
    ok(
        "SELECT id, name, email FROM user",
        q(cols(&["id", "name", "email"]), "user", None, None),
    );
}

#[test]
fn commas_without_spaces() {
    ok(
        "SELECT name,age,city FROM user",
        q(cols(&["name", "age", "city"]), "user", None, None),
    );
}

#[test]
fn identifier_case_kept() {
    ok(
        "SELECT Name, AGE FROM User",
        q(cols(&["Name", "AGE"]), "User", None, None),
    );
}

#[test]
fn dotted_table_name() {
    ok(
        "SELECT name FROM people.csv",
        q(cols(&["name"]), "people.csv", None, None),
    );
}

#[test]
fn underscore_and_hyphen_names() {
    ok(
        "SELECT first_name FROM first-name",
        q(cols(&["first_name"]), "first-name", None, None),
    );
}

#[test]
fn keywords_lowercase() {
    ok(
        "select name from user",
        q(cols(&["name"]), "user", None, None),
    );
}

#[test]
fn keywords_mixed_case() {
    ok(
        "SeLeCt name FrOm user WhErE age > 30 OrDeR bY age",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::GreaterThan, num(30.0)),
            Some("age"),
        ),
    );
}

#[test]
fn leading_trailing_whitespace() {
    ok(
        "  SELECT name FROM user  ",
        q(cols(&["name"]), "user", None, None),
    );
}

#[test]
fn tabs_and_newlines() {
    ok(
        "SELECT   name\tFROM\nuser",
        q(cols(&["name"]), "user", None, None),
    );
}

#[test]
fn crlf_whitespace() {
    ok(
        "SELECT\r\nname\rFROM user",
        q(cols(&["name"]), "user", None, None),
    );
}

// --- WHERE operators / values ---

#[test]
fn where_greater_than() {
    ok(
        "SELECT name, age FROM user WHERE age > 30",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::GreaterThan, num(30.0)),
            None,
        ),
    );
}

#[test]
fn where_greater_or_equal() {
    ok(
        "SELECT name FROM user WHERE age >= 30",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::GreaterOrEqual, num(30.0)),
            None,
        ),
    );
}

#[test]
fn where_less_than() {
    ok(
        "SELECT name, age FROM user WHERE age < 18",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::LessThan, num(18.0)),
            None,
        ),
    );
}

#[test]
fn where_less_or_equal() {
    ok(
        "SELECT name FROM user WHERE age <= 18",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::LessOrEqual, num(18.0)),
            None,
        ),
    );
}

#[test]
fn where_equal_number() {
    ok(
        "SELECT name, age FROM user WHERE age = 25",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::Equal, num(25.0)),
            None,
        ),
    );
}

#[test]
fn where_not_equal_number() {
    ok(
        "SELECT name, age FROM user WHERE age != 0",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::NotEqual, num(0.0)),
            None,
        ),
    );
}

#[test]
fn operators_without_spaces() {
    ok(
        "SELECT name FROM user WHERE age>=30",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::GreaterOrEqual, num(30.0)),
            None,
        ),
    );
    ok(
        "SELECT name FROM user WHERE age<=18",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::LessOrEqual, num(18.0)),
            None,
        ),
    );
    ok(
        "SELECT name FROM user WHERE age!=0",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::NotEqual, num(0.0)),
            None,
        ),
    );
}

#[test]
fn where_float() {
    ok(
        "SELECT score FROM exam WHERE score = 3.5",
        q(
            cols(&["score"]),
            "exam",
            cond("score", Operator::Equal, num(3.5)),
            None,
        ),
    );
}

#[test]
fn where_negative_number() {
    ok(
        "SELECT name FROM user WHERE age > -5",
        q(
            cols(&["name"]),
            "user",
            cond("age", Operator::GreaterThan, num(-5.0)),
            None,
        ),
    );
}

#[test]
fn where_string_equal() {
    ok(
        "SELECT name, age FROM user WHERE name = 'Ada'",
        q(
            cols(&["name", "age"]),
            "user",
            cond("name", Operator::Equal, text("Ada")),
            None,
        ),
    );
}

#[test]
fn where_string_with_spaces() {
    ok(
        "SELECT name FROM user WHERE name = 'Ada Lovelace'",
        q(
            cols(&["name"]),
            "user",
            cond("name", Operator::Equal, text("Ada Lovelace")),
            None,
        ),
    );
}

#[test]
fn where_empty_string() {
    ok(
        "SELECT name FROM user WHERE name = ''",
        q(
            cols(&["name"]),
            "user",
            cond("name", Operator::Equal, text("")),
            None,
        ),
    );
}

#[test]
fn where_double_quoted_string() {
    ok(
        r#"SELECT city FROM user WHERE city = "Lisbon""#,
        q(
            cols(&["city"]),
            "user",
            cond("city", Operator::Equal, text("Lisbon")),
            None,
        ),
    );
}

#[test]
fn keyword_inside_string_is_value() {
    ok(
        "SELECT name FROM user WHERE city = 'FROM Oslo'",
        q(
            cols(&["name"]),
            "user",
            cond("city", Operator::Equal, text("FROM Oslo")),
            None,
        ),
    );
}

#[test]
fn string_keeps_ops_inside() {
    ok(
        "SELECT note FROM log WHERE note = 'age > 30'",
        q(
            cols(&["note"]),
            "log",
            cond("note", Operator::Equal, text("age > 30")),
            None,
        ),
    );
}

#[test]
fn where_email_string() {
    ok(
        "SELECT id, email FROM user WHERE email = 'ada@example.com'",
        q(
            cols(&["id", "email"]),
            "user",
            cond("email", Operator::Equal, text("ada@example.com")),
            None,
        ),
    );
}

#[test]
fn where_string_not_equal() {
    ok(
        "SELECT title, price FROM product WHERE title != 'draft'",
        q(
            cols(&["title", "price"]),
            "product",
            cond("title", Operator::NotEqual, text("draft")),
            None,
        ),
    );
}

#[test]
fn star_with_where() {
    ok(
        "SELECT * FROM user WHERE age > 30",
        q(
            Projection::All,
            "user",
            cond("age", Operator::GreaterThan, num(30.0)),
            None,
        ),
    );
}

// --- ORDER BY ---

#[test]
fn order_by_age() {
    ok(
        "SELECT name, age FROM user ORDER BY age",
        q(cols(&["name", "age"]), "user", None, Some("age")),
    );
}

#[test]
fn order_by_name() {
    ok(
        "SELECT name, age FROM user ORDER BY name",
        q(cols(&["name", "age"]), "user", None, Some("name")),
    );
}

#[test]
fn star_with_order_by() {
    ok(
        "SELECT * FROM user ORDER BY name",
        q(Projection::All, "user", None, Some("name")),
    );
}

// --- WHERE + ORDER BY ---

#[test]
fn where_and_order_by() {
    ok(
        "SELECT name, age FROM user WHERE age > 30 ORDER BY age",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::GreaterThan, num(30.0)),
            Some("age"),
        ),
    );
}

#[test]
fn where_lt_order_by_name() {
    ok(
        "SELECT name, age FROM user WHERE age < 50 ORDER BY name",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::LessThan, num(50.0)),
            Some("name"),
        ),
    );
}

#[test]
fn where_id_eq_order_by() {
    ok(
        "SELECT id, name FROM user WHERE id = 1 ORDER BY name",
        q(
            cols(&["id", "name"]),
            "user",
            cond("id", Operator::Equal, num(1.0)),
            Some("name"),
        ),
    );
}

#[test]
fn where_string_and_order_by() {
    ok(
        "SELECT name, age FROM user WHERE name = 'Ada' ORDER BY age",
        q(
            cols(&["name", "age"]),
            "user",
            cond("name", Operator::Equal, text("Ada")),
            Some("age"),
        ),
    );
}

#[test]
fn star_where_order_by() {
    ok(
        "SELECT * FROM user WHERE age > 30 ORDER BY age",
        q(
            Projection::All,
            "user",
            cond("age", Operator::GreaterThan, num(30.0)),
            Some("age"),
        ),
    );
}

#[test]
fn examples_from_md() {
    ok(
        "SELECT title, price FROM product WHERE price > 100",
        q(
            cols(&["title", "price"]),
            "product",
            cond("price", Operator::GreaterThan, num(100.0)),
            None,
        ),
    );
    ok(
        "SELECT title, price FROM product WHERE price < 50 ORDER BY price",
        q(
            cols(&["title", "price"]),
            "product",
            cond("price", Operator::LessThan, num(50.0)),
            Some("price"),
        ),
    );
    ok(
        "SELECT name FROM city WHERE population > 1000000 ORDER BY name",
        q(
            cols(&["name"]),
            "city",
            cond("population", Operator::GreaterThan, num(1000000.0)),
            Some("name"),
        ),
    );
    ok(
        "SELECT name, city FROM user WHERE city = 'London'",
        q(
            cols(&["name", "city"]),
            "user",
            cond("city", Operator::Equal, text("London")),
            None,
        ),
    );
}

#[test]
fn no_spaces_around_ops_and_commas() {
    ok(
        "SELECT name,age FROM user WHERE age>30 ORDER BY age",
        q(
            cols(&["name", "age"]),
            "user",
            cond("age", Operator::GreaterThan, num(30.0)),
            Some("age"),
        ),
    );
}

// --- errors: structure ---

#[test]
fn err_empty() {
    err("");
}

#[test]
fn err_whitespace_only() {
    err("  \t\n  ");
}

#[test]
fn err_missing_select() {
    err("FROM user");
}

#[test]
fn err_select_only() {
    err("SELECT");
}

#[test]
fn err_empty_select() {
    err("SELECT FROM user");
}

#[test]
fn err_trailing_comma() {
    err("SELECT name, FROM user");
}

#[test]
fn err_leading_comma() {
    err("SELECT , name FROM user");
}

#[test]
fn err_double_comma() {
    err("SELECT name,, age FROM user");
}

#[test]
fn err_star_then_column() {
    err("SELECT *, name FROM user");
}

#[test]
fn err_missing_from() {
    err("SELECT name user");
}

#[test]
fn err_missing_table() {
    err("SELECT * FROM");
}

#[test]
fn err_table_is_keyword() {
    err("SELECT name FROM FROM");
}

#[test]
fn err_reserved_word_as_column() {
    err("SELECT order FROM user");
}

// --- errors: WHERE / ORDER BY ---

#[test]
fn err_where_only() {
    err("SELECT name FROM user WHERE");
}

#[test]
fn err_incomplete_where() {
    err("SELECT name FROM user WHERE age >");
}

#[test]
fn err_where_missing_operator() {
    err("SELECT name FROM user WHERE age 30");
}

#[test]
fn err_where_identifier_value() {
    err("SELECT name FROM user WHERE age > other");
}

#[test]
fn err_order_without_by() {
    err("SELECT name FROM user ORDER age");
}

#[test]
fn err_order_without_column() {
    err("SELECT name FROM user ORDER BY");
}

#[test]
fn err_order_before_where() {
    err("SELECT name FROM user ORDER BY age WHERE age > 1");
}

#[test]
fn err_double_where() {
    err("SELECT name FROM user WHERE age > 30 WHERE id = 1");
}

#[test]
fn err_double_order_by() {
    err("SELECT name FROM user ORDER BY age ORDER BY name");
}

#[test]
fn err_trailing_junk() {
    err("SELECT name FROM user extra");
}

#[test]
fn err_and_not_supported() {
    err("SELECT name FROM user WHERE age > 30 AND id = 1");
}

// --- errors: tokenizer failures bubble up ---

#[test]
fn err_tokenize_bang() {
    err("SELECT name FROM user WHERE age ! 1");
}

#[test]
fn err_unterminated_string() {
    err("SELECT name FROM user WHERE name = 'Ada");
}

#[test]
fn err_unterminated_double_quote() {
    err(r#"SELECT name FROM user WHERE name = "Ada"#);
}
