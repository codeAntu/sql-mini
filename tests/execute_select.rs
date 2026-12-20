mod common;
use common::ok;

#[test]
fn star_all_rows() {
    ok(
        "SELECT * FROM users",
        &[
            "id", "name", "email", "age", "phone", "city", "country", "is_active",
            "created_at",
        ],
        &[
            &[
                "1",
                "Ada Lovelace",
                "ada@example.com",
                "36",
                "+44-20-555-0101",
                "London",
                "UK",
                "true",
                "2024-01-10",
            ],
            &[
                "2",
                "Alan Turing",
                "alan@example.com",
                "41",
                "+44-20-555-0102",
                "Manchester",
                "UK",
                "true",
                "2024-02-14",
            ],
            &[
                "3",
                "Grace Hopper",
                "grace@example.com",
                "85",
                "+1-202-555-0103",
                "Washington",
                "USA",
                "true",
                "2024-03-01",
            ],
            &[
                "4",
                "Linus Torvalds",
                "linus@example.com",
                "54",
                "+358-9-555-0104",
                "Helsinki",
                "Finland",
                "true",
                "2024-03-20",
            ],
            &[
                "5",
                "Margaret Hamilton",
                "margaret@example.com",
                "87",
                "+1-617-555-0105",
                "Boston",
                "USA",
                "true",
                "2024-04-05",
            ],
            &[
                "6",
                "Donald Knuth",
                "don@example.com",
                "86",
                "+1-650-555-0106",
                "Stanford",
                "USA",
                "true",
                "2024-04-18",
            ],
            &[
                "7",
                "Barbara Liskov",
                "barbara@example.com",
                "84",
                "+1-617-555-0107",
                "Cambridge",
                "USA",
                "false",
                "2024-05-02",
            ],
            &[
                "8",
                "Tim Berners-Lee",
                "tim@example.com",
                "69",
                "+44-1865-555-0108",
                "Oxford",
                "UK",
                "true",
                "2024-05-15",
            ],
            &[
                "9",
                "Katherine Johnson",
                "katherine@example.com",
                "98",
                "+1-757-555-0109",
                "Hampton",
                "USA",
                "true",
                "2024-06-01",
            ],
            &[
                "10",
                "Dennis Ritchie",
                "dennis@example.com",
                "70",
                "+1-908-555-0110",
                "Summit",
                "USA",
                "false",
                "2024-06-20",
            ],
            &[
                "11",
                "Ken Thompson",
                "ken@example.com",
                "81",
                "+1-212-555-0111",
                "New York",
                "USA",
                "true",
                "2024-07-04",
            ],
            &[
                "12",
                "Radia Perlman",
                "radia@example.com",
                "73",
                "+1-503-555-0112",
                "Portland",
                "USA",
                "true",
                "2024-07-22",
            ],
        ],
    );
}

#[test]
fn one_column() {
    ok(
        "SELECT name FROM users",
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
fn two_columns() {
    ok(
        "SELECT name, age FROM users",
        &["name", "age"],
        &[
            &["Ada Lovelace", "36"],
            &["Alan Turing", "41"],
            &["Grace Hopper", "85"],
            &["Linus Torvalds", "54"],
            &["Margaret Hamilton", "87"],
            &["Donald Knuth", "86"],
            &["Barbara Liskov", "84"],
            &["Tim Berners-Lee", "69"],
            &["Katherine Johnson", "98"],
            &["Dennis Ritchie", "70"],
            &["Ken Thompson", "81"],
            &["Radia Perlman", "73"],
        ],
    );
}

#[test]
fn three_columns() {
    ok(
        "SELECT id, name, city FROM users",
        &["id", "name", "city"],
        &[
            &["1", "Ada Lovelace", "London"],
            &["2", "Alan Turing", "Manchester"],
            &["3", "Grace Hopper", "Washington"],
            &["4", "Linus Torvalds", "Helsinki"],
            &["5", "Margaret Hamilton", "Boston"],
            &["6", "Donald Knuth", "Stanford"],
            &["7", "Barbara Liskov", "Cambridge"],
            &["8", "Tim Berners-Lee", "Oxford"],
            &["9", "Katherine Johnson", "Hampton"],
            &["10", "Dennis Ritchie", "Summit"],
            &["11", "Ken Thompson", "New York"],
            &["12", "Radia Perlman", "Portland"],
        ],
    );
}

#[test]
fn column_order_follows_select() {
    ok(
        "SELECT age, name FROM users",
        &["age", "name"],
        &[
            &["36", "Ada Lovelace"],
            &["41", "Alan Turing"],
            &["85", "Grace Hopper"],
            &["54", "Linus Torvalds"],
            &["87", "Margaret Hamilton"],
            &["86", "Donald Knuth"],
            &["84", "Barbara Liskov"],
            &["69", "Tim Berners-Lee"],
            &["98", "Katherine Johnson"],
            &["70", "Dennis Ritchie"],
            &["81", "Ken Thompson"],
            &["73", "Radia Perlman"],
        ],
    );
}

#[test]
fn column_spelling_follows_query() {
    ok(
        "SELECT Name, AGE FROM users",
        &["Name", "AGE"],
        &[
            &["Ada Lovelace", "36"],
            &["Alan Turing", "41"],
            &["Grace Hopper", "85"],
            &["Linus Torvalds", "54"],
            &["Margaret Hamilton", "87"],
            &["Donald Knuth", "86"],
            &["Barbara Liskov", "84"],
            &["Tim Berners-Lee", "69"],
            &["Katherine Johnson", "98"],
            &["Dennis Ritchie", "70"],
            &["Ken Thompson", "81"],
            &["Radia Perlman", "73"],
        ],
    );
}

#[test]
fn table_name_title_case() {
    ok(
        "SELECT name FROM Users",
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
fn table_name_upper_case() {
    ok(
        "SELECT name FROM USERS",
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
fn table_name_with_csv_suffix() {
    ok(
        "SELECT name FROM users.csv",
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
fn star_one_row() {
    ok(
        "SELECT * FROM users WHERE id = 1",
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
fn empty_result_keeps_columns() {
    ok("SELECT name, age FROM users WHERE age > 1000", &["name", "age"], &[]);
}

#[test]
fn empty_star_keeps_header_columns() {
    ok(
        "SELECT * FROM users WHERE age = 0",
        &[
            "id", "name", "email", "age", "phone", "city", "country", "is_active",
            "created_at",
        ],
        &[],
    );
}
