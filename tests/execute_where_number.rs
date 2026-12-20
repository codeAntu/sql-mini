mod common;
use common::ok;

#[test]
fn greater_than() {
    ok(
        "SELECT name FROM users WHERE age > 80",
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
fn greater_than_boundary() {
    ok(
        "SELECT name FROM users WHERE age > 36",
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
fn greater_than_matches_all() {
    ok(
        "SELECT name FROM users WHERE age > 30",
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
fn greater_than_matches_none() {
    ok("SELECT name FROM users WHERE age > 98", &["name"], &[]);
}

#[test]
fn greater_or_equal() {
    ok(
        "SELECT name FROM users WHERE age >= 85",
        &["name"],
        &[
            &["Grace Hopper"],
            &["Margaret Hamilton"],
            &["Donald Knuth"],
            &["Katherine Johnson"],
        ],
    );
}

#[test]
fn greater_or_equal_includes_min() {
    ok(
        "SELECT name FROM users WHERE age >= 36",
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
fn greater_or_equal_max() {
    ok(
        "SELECT name FROM users WHERE age >= 98",
        &["name"],
        &[&["Katherine Johnson"]],
    );
}

#[test]
fn less_than() {
    ok(
        "SELECT name FROM users WHERE age < 50",
        &["name"],
        &[&["Ada Lovelace"], &["Alan Turing"]],
    );
}

#[test]
fn less_than_matches_none() {
    ok("SELECT name FROM users WHERE age < 36", &["name"], &[]);
}

#[test]
fn less_than_next_value() {
    ok(
        "SELECT name FROM users WHERE age < 41",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn less_or_equal() {
    ok(
        "SELECT name FROM users WHERE age <= 54",
        &["name"],
        &[&["Ada Lovelace"], &["Alan Turing"], &["Linus Torvalds"]],
    );
}

#[test]
fn less_or_equal_min() {
    ok(
        "SELECT name FROM users WHERE age <= 36",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn less_or_equal_next_value() {
    ok(
        "SELECT name FROM users WHERE age <= 41",
        &["name"],
        &[&["Ada Lovelace"], &["Alan Turing"]],
    );
}

#[test]
fn equal() {
    ok(
        "SELECT name FROM users WHERE age = 70",
        &["name"],
        &[&["Dennis Ritchie"]],
    );
}

#[test]
fn equal_min() {
    ok(
        "SELECT name FROM users WHERE age = 36",
        &["name"],
        &[&["Ada Lovelace"]],
    );
}

#[test]
fn equal_max() {
    ok(
        "SELECT name FROM users WHERE age = 98",
        &["name"],
        &[&["Katherine Johnson"]],
    );
}

#[test]
fn equal_none() {
    ok("SELECT name FROM users WHERE age = 0", &["name"], &[]);
}

#[test]
fn not_equal() {
    ok(
        "SELECT name FROM users WHERE age != 70",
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
            &["Ken Thompson"],
            &["Radia Perlman"],
        ],
    );
}

#[test]
fn not_equal_min() {
    ok(
        "SELECT name FROM users WHERE age != 36",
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
fn id_equal() {
    ok(
        "SELECT name FROM users WHERE id = 12",
        &["name"],
        &[&["Radia Perlman"]],
    );
}

#[test]
fn id_greater_than() {
    ok(
        "SELECT name FROM users WHERE id > 10",
        &["name"],
        &[&["Ken Thompson"], &["Radia Perlman"]],
    );
}

#[test]
fn id_less_or_equal() {
    ok(
        "SELECT name FROM users WHERE id <= 2",
        &["name"],
        &[&["Ada Lovelace"], &["Alan Turing"]],
    );
}

#[test]
fn filter_column_not_in_select() {
    ok(
        "SELECT name FROM users WHERE age = 85",
        &["name"],
        &[&["Grace Hopper"]],
    );
}

#[test]
fn no_match_large_number() {
    ok("SELECT name, age FROM users WHERE age > 1000", &["name", "age"], &[]);
}
