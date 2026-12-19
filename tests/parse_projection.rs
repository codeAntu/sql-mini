use sql_mini::{parse_projection, tokenize_query, Keyword, Projection, Token};

fn after_select(q: &str) -> std::iter::Peekable<std::vec::IntoIter<Token>> {
    let mut tokens = tokenize_query(q).unwrap().into_iter().peekable();
    assert_eq!(tokens.next(), Some(Token::Keyword(Keyword::Select)));
    tokens
}

fn assert_proj(q: &str, expected: Projection) {
    let mut tokens = after_select(q);
    assert_eq!(parse_projection(&mut tokens).unwrap(), expected);
    assert_eq!(
        tokens.next(),
        Some(Token::Keyword(Keyword::From)),
        "FROM must still be next after projection"
    );
}

#[test]
fn star() {
    assert_proj("SELECT * FROM user", Projection::All);
}

#[test]
fn star_glued() {
    assert_proj("SELECT*FROM user", Projection::All);
}

#[test]
fn single_column() {
    assert_proj(
        "SELECT name FROM user",
        Projection::Columns(vec!["name".into()]),
    );
}

#[test]
fn two_columns() {
    assert_proj(
        "SELECT name, age FROM user",
        Projection::Columns(vec!["name".into(), "age".into()]),
    );
}

#[test]
fn three_columns() {
    assert_proj(
        "SELECT id, name, email FROM user",
        Projection::Columns(vec!["id".into(), "name".into(), "email".into()]),
    );
}

#[test]
fn commas_without_spaces() {
    assert_proj(
        "SELECT name,age,city FROM user",
        Projection::Columns(vec!["name".into(), "age".into(), "city".into()]),
    );
}

#[test]
fn identifier_case_kept() {
    assert_proj(
        "SELECT Name, AGE FROM user",
        Projection::Columns(vec!["Name".into(), "AGE".into()]),
    );
}

#[test]
fn dotted_column_name() {
    assert_proj(
        "SELECT people.name FROM user",
        Projection::Columns(vec!["people.name".into()]),
    );
}

#[test]
fn then_where_still_has_from() {
    assert_proj(
        "SELECT name, age FROM user WHERE age > 30",
        Projection::Columns(vec!["name".into(), "age".into()]),
    );
}

#[test]
fn then_order_by() {
    assert_proj(
        "SELECT title, price FROM product ORDER BY price",
        Projection::Columns(vec!["title".into(), "price".into()]),
    );
}

#[test]
fn star_then_where() {
    assert_proj("SELECT * FROM user WHERE age > 30", Projection::All);
}
