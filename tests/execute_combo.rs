mod common;
use common::ok;

#[test]
fn age_greater_than_order_by_age() {
    ok(
        "SELECT name, age FROM users WHERE age > 80 ORDER BY age",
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
fn age_greater_than_order_by_name() {
    ok(
        "SELECT name FROM users WHERE age > 80 ORDER BY name",
        &["name"],
        &[
            &["Barbara Liskov"],
            &["Donald Knuth"],
            &["Grace Hopper"],
            &["Katherine Johnson"],
            &["Ken Thompson"],
            &["Margaret Hamilton"],
        ],
    );
}

#[test]
fn age_greater_or_equal_order_by_age() {
    ok(
        "SELECT name FROM users WHERE age >= 85 ORDER BY age",
        &["name"],
        &[
            &["Grace Hopper"],
            &["Donald Knuth"],
            &["Margaret Hamilton"],
            &["Katherine Johnson"],
        ],
    );
}

#[test]
fn age_less_than_order_by_name() {
    ok(
        "SELECT name, age FROM users WHERE age < 50 ORDER BY name",
        &["name", "age"],
        &[&["Ada Lovelace", "36"], &["Alan Turing", "41"]],
    );
}

#[test]
fn country_uk_order_by_age() {
    ok(
        "SELECT name, age FROM users WHERE country = 'UK' ORDER BY age",
        &["name", "age"],
        &[
            &["Ada Lovelace", "36"],
            &["Alan Turing", "41"],
            &["Tim Berners-Lee", "69"],
        ],
    );
}

#[test]
fn country_not_uk_order_by_name() {
    ok(
        "SELECT name FROM users WHERE country != 'UK' ORDER BY name",
        &["name"],
        &[
            &["Barbara Liskov"],
            &["Dennis Ritchie"],
            &["Donald Knuth"],
            &["Grace Hopper"],
            &["Katherine Johnson"],
            &["Ken Thompson"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn city_greater_than_m_order_by_city() {
    ok(
        "SELECT name, city FROM users WHERE city > 'M' ORDER BY city",
        &["name", "city"],
        &[
            &["Alan Turing", "Manchester"],
            &["Ken Thompson", "New York"],
            &["Tim Berners-Lee", "Oxford"],
            &["Radia Perlman", "Portland"],
            &["Donald Knuth", "Stanford"],
            &["Dennis Ritchie", "Summit"],
            &["Grace Hopper", "Washington"],
        ],
    );
}

#[test]
fn is_active_false_order_by_age() {
    ok(
        "SELECT name, age FROM users WHERE is_active = 'false' ORDER BY age",
        &["name", "age"],
        &[&["Dennis Ritchie", "70"], &["Barbara Liskov", "84"]],
    );
}

#[test]
fn one_row_still_orders() {
    ok(
        "SELECT name FROM users WHERE age = 36 ORDER BY name",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn empty_filter_then_order() {
    ok(
        "SELECT name FROM users WHERE age > 1000 ORDER BY name",
        &["name"],
        &[],
    );
}

#[test]
fn select_after_order_unselected_column() {
    ok(
        "SELECT name FROM users WHERE age > 80 ORDER BY age",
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
fn reversed_columns_after_filter_and_order() {
    ok(
        "SELECT age, Name FROM users WHERE age < 50 ORDER BY name",
        &["age", "Name"],
        &[&["36", "Ada Lovelace"], &["41", "Alan Turing"]],
    );
}

#[test]
fn star_with_filter_and_order() {
    ok(
        "SELECT * FROM users WHERE id = 1 ORDER BY name",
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
fn case_insensitive_combo() {
    ok(
        "SELECT Name, AGE FROM Users WHERE Age > 80 ORDER BY Age",
        &["Name", "AGE"],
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
