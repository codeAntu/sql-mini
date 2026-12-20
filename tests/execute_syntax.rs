mod common;
use common::ok;

#[test]
fn keywords_lowercase() {
    ok(
        "select name from users where age = 36",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn keywords_mixed_case() {
    ok(
        "SeLeCt name FrOm users WhErE age > 80 OrDeR bY age",
        &["name"],
        &[
            &["Ken Thompson"],
            &["Barbara Liskov"],
            &["Grace Hopper"],
            &["Donald Knuth"],
            &["Margaret Hamilton"],
            &["Katherine Johnson"],
        ],
    );
}

#[test]
fn star_glued_to_keywords() {
    ok(
        "SELECT*FROM users WHERE id = 1",
        &[
            "id", "name", "email", "age", "phone", "city", "country", "is_active",
            "created_at",
        ],
        &[&[
            "1",
            "Ada Lovelace",
            "ada@example.com",
            "36",
            "+44-20-555-0101",
            "London",
            "UK",
            "true",
            "2024-01-10",
        ]],
    );
}

#[test]
fn commas_without_spaces() {
    ok(
        "SELECT name,age,city FROM users WHERE id = 1",
        &["name", "age", "city"],
        &[&["Ada Lovelace", "36", "London"]],
    );
}

#[test]
fn operators_without_spaces() {
    ok(
        "SELECT name FROM users WHERE age>80",
        &["name"],
        &[
            &["Grace Hopper"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Barbara Liskov"],
            &["Katherine Johnson"],
            &["Ken Thompson"],
        ],
    );
}

#[test]
fn full_query_without_spaces() {
    ok(
        "SELECT name,age FROM users WHERE age>80 ORDER BY age",
        &["name", "age"],
        &[
            &["Ken Thompson", "81"],
            &["Barbara Liskov", "84"],
            &["Grace Hopper", "85"],
            &["Donald Knuth", "86"],
            &["Margaret Hamilton", "87"],
            &["Katherine Johnson", "98"],
        ],
    );
}

#[test]
fn leading_trailing_whitespace() {
    ok(
        "  SELECT name FROM users WHERE age = 36  ",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn tabs_and_newlines() {
    ok(
        "SELECT\tname\nFROM\nusers\nWHERE\tage\t=\t36",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn crlf_whitespace() {
    ok(
        "SELECT\r\nname\rFROM users WHERE age = 36",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn float_equals_integer_age() {
    ok(
        "SELECT name FROM users WHERE age = 36.0",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn negative_number_matches_all_ages() {
    ok(
        "SELECT name FROM users WHERE age > -1",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Grace Hopper"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Barbara Liskov"],
            &["Tim Berners-Lee"],
            &["Katherine Johnson"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn double_quoted_string() {
    ok(
        r#"SELECT name FROM users WHERE city = "London""#,
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn empty_string_matches_none() {
    ok("SELECT name FROM users WHERE city = ''", &["name"], &[]);
}

#[test]
fn not_equal_without_spaces() {
    ok(
        "SELECT name FROM users WHERE age!=36",
        &["name"],
        &[
            &["Alan Turing"],
            &["Grace Hopper"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Barbara Liskov"],
            &["Tim Berners-Lee"],
            &["Katherine Johnson"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn greater_or_equal_without_spaces() {
    ok(
        "SELECT name FROM users WHERE age>=98",
        &["name"],
        &[&["Katherine Johnson"]],
    );
}
