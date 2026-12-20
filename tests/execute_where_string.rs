mod common;
use common::ok;

#[test]
fn equal() {
    ok(
        "SELECT name FROM users WHERE city = 'London'",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn equal_is_case_sensitive() {
    ok("SELECT name FROM users WHERE city = 'london'", &["name"], &[]);
}

#[test]
fn equal_new_york() {
    ok(
        "SELECT name FROM users WHERE city = 'New York'",
        &["name"],
        &[&["Ken Thompson"]],
    );
}

#[test]
fn equal_email() {
    ok(
        "SELECT name FROM users WHERE email = 'ada@example.com'",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn equal_full_name() {
    ok(
        "SELECT city FROM users WHERE name = 'Ada Lovelace'",
        &["city"],
        &[&["London"]],
    );
}

#[test]
fn equal_none() {
    ok("SELECT name FROM users WHERE city = 'Paris'", &["name"], &[]);
}

#[test]
fn not_equal() {
    ok(
        "SELECT name FROM users WHERE city != 'London'",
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
fn country_equal_uk() {
    ok(
        "SELECT name FROM users WHERE country = 'UK'",
        &["name"],
        &[&["Ada Lovelace"], &["Alan Turing"], &["Tim Berners-Lee"]],
    );
}

#[test]
fn country_equal_finland() {
    ok(
        "SELECT name FROM users WHERE country = 'Finland'",
        &["name"],
        &[&["Linus Torvalds"]],
    );
}

#[test]
fn country_equal_usa() {
    ok(
        "SELECT name FROM users WHERE country = 'USA'",
        &["name"],
        &[
            &["Grace Hopper"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Barbara Liskov"],
            &["Katherine Johnson"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn country_not_equal_uk() {
    ok(
        "SELECT name FROM users WHERE country != 'UK'",
        &["name"],
        &[
            &["Grace Hopper"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Barbara Liskov"],
            &["Katherine Johnson"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn country_greater_than_uk() {
    ok(
        "SELECT name FROM users WHERE country > 'UK'",
        &["name"],
        &[
            &["Grace Hopper"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Barbara Liskov"],
            &["Katherine Johnson"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn country_greater_or_equal_uk() {
    ok(
        "SELECT name FROM users WHERE country >= 'UK'",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Grace Hopper"],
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
fn country_less_than_uk() {
    ok(
        "SELECT name FROM users WHERE country < 'UK'",
        &["name"],
        &[&["Linus Torvalds"]],
    );
}

#[test]
fn country_less_or_equal_uk() {
    ok(
        "SELECT name FROM users WHERE country <= 'UK'",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Linus Torvalds"],
            &["Tim Berners-Lee"],
        ],
    );
}

#[test]
fn city_greater_than_m() {
    ok(
        "SELECT name FROM users WHERE city > 'M'",
        &["name"],
        &[
            &["Alan Turing"],
            &["Grace Hopper"],
            &["Donald Knuth"],
            &["Tim Berners-Lee"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn city_greater_or_equal_m() {
    ok(
        "SELECT name FROM users WHERE city >= 'M'",
        &["name"],
        &[
            &["Alan Turing"],
            &["Grace Hopper"],
            &["Donald Knuth"],
            &["Tim Berners-Lee"],
            &["Dennis Ritchie"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn city_less_than_c() {
    ok(
        "SELECT name FROM users WHERE city < 'C'",
        &["name"],
        &[&["Margaret Hamilton"]],
    );
}

#[test]
fn city_less_or_equal_c() {
    ok(
        "SELECT name FROM users WHERE city <= 'C'",
        &["name"],
        &[&["Margaret Hamilton"]],
    );
}

#[test]
fn name_greater_than_m() {
    ok(
        "SELECT name FROM users WHERE name > 'M'",
        &["name"],
        &[&["Margaret Hamilton"], &["Tim Berners-Lee"], &["Radia Perlman"]],
    );
}

#[test]
fn is_active_true() {
    ok(
        "SELECT name FROM users WHERE is_active = 'true'",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Grace Hopper"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Tim Berners-Lee"],
            &["Katherine Johnson"],
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn is_active_false() {
    ok(
        "SELECT name FROM users WHERE is_active = 'false'",
        &["name"],
        &[&["Barbara Liskov"], &["Dennis Ritchie"]],
    );
}

#[test]
fn is_active_not_true() {
    ok(
        "SELECT name FROM users WHERE is_active != 'true'",
        &["name"],
        &[&["Barbara Liskov"], &["Dennis Ritchie"]],
    );
}

#[test]
fn created_at_equal() {
    ok(
        "SELECT name FROM users WHERE created_at = '2024-07-04'",
        &["name"],
        &[&["Ken Thompson"]],
    );
}

#[test]
fn created_at_greater_than() {
    ok(
        "SELECT name FROM users WHERE created_at > '2024-07-01'",
        &["name"],
        &[&["Ken Thompson"], &["Radia Perlman"]],
    );
}
