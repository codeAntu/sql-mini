mod common;
use common::ok;

#[test]
fn by_age() {
    ok(
        "SELECT name FROM users ORDER BY age",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Linus Torvalds"],
            &["Tim Berners-Lee"],
            &["Dennis Ritchie"],
            &["Radia Perlman"],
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
fn by_name() {
    ok(
        "SELECT name FROM users ORDER BY name",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Barbara Liskov"],
            &["Dennis Ritchie"],
            &["Donald Knuth"],
            &["Grace Hopper"],
            &["Katherine Johnson"],
            &["Ken Thompson"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Radia Perlman"],
            &["Tim Berners-Lee"],
        ],
    );
}

#[test]
fn by_city() {
    ok(
        "SELECT name FROM users ORDER BY city",
        &["name"],
        &[
            &["Margaret Hamilton"],
            &["Barbara Liskov"],
            &["Katherine Johnson"],
            &["Linus Torvalds"],
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Ken Thompson"],
            &["Tim Berners-Lee"],
            &["Radia Perlman"],
            &["Donald Knuth"],
            &["Dennis Ritchie"],
            &["Grace Hopper"],
        ],
    );
}

#[test]
fn by_country() {
    ok(
        "SELECT name FROM users ORDER BY country",
        &["name"],
        &[
            &["Linus Torvalds"],
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Tim Berners-Lee"],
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
fn by_id() {
    ok(
        "SELECT name FROM users ORDER BY id",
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
fn by_email() {
    ok(
        "SELECT name FROM users ORDER BY email",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Barbara Liskov"],
            &["Dennis Ritchie"],
            &["Donald Knuth"],
            &["Grace Hopper"],
            &["Katherine Johnson"],
            &["Ken Thompson"],
            &["Linus Torvalds"],
            &["Margaret Hamilton"],
            &["Radia Perlman"],
            &["Tim Berners-Lee"],
        ],
    );
}

#[test]
fn by_is_active() {
    ok(
        "SELECT name FROM users ORDER BY is_active",
        &["name"],
        &[
            &["Barbara Liskov"],
            &["Dennis Ritchie"],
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
fn by_created_at() {
    ok(
        "SELECT name FROM users ORDER BY created_at",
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
fn unselected_column() {
    ok(
        "SELECT name FROM users ORDER BY age",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Linus Torvalds"],
            &["Tim Berners-Lee"],
            &["Dennis Ritchie"],
            &["Radia Perlman"],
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
fn keeps_select_column_order() {
    ok(
        "SELECT age, name FROM users ORDER BY name",
        &["age", "name"],
        &[
            &["36", "Ada Lovelace"],
            &["41", "Alan Turing"],
            &["84", "Barbara Liskov"],
            &["70", "Dennis Ritchie"],
            &["86", "Donald Knuth"],
            &["85", "Grace Hopper"],
            &["98", "Katherine Johnson"],
            &["81", "Ken Thompson"],
            &["54", "Linus Torvalds"],
            &["87", "Margaret Hamilton"],
            &["73", "Radia Perlman"],
            &["69", "Tim Berners-Lee"],
        ],
    );
}

#[test]
fn column_name_case_insensitive() {
    ok(
        "SELECT name FROM users ORDER BY Age",
        &["name"],
        &[
            &["Ada Lovelace"],
            &["Alan Turing"],
            &["Linus Torvalds"],
            &["Tim Berners-Lee"],
            &["Dennis Ritchie"],
            &["Radia Perlman"],
            &["Ken Thompson"],
            &["Barbara Liskov"],
            &["Grace Hopper"],
            &["Donald Knuth"],
            &["Margaret Hamilton"],
            &["Katherine Johnson"],
        ],
    );
}
