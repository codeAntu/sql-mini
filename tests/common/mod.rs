#![allow(dead_code)]

use sql_mini::{execute_query, parse_query, tokenize_query, QueryResult};

pub fn run(sql: &str) -> Result<QueryResult, String> {
    let query = parse_query(tokenize_query(sql).map_err(|e| format!("{e:?}"))?)?;
    execute_query(&query)
}

pub fn ok(sql: &str, columns: &[&str], rows: &[&[&str]]) {
    let got = run(sql).unwrap_or_else(|e| panic!("{sql}\n{e}"));
    let expected = QueryResult {
        columns: columns.iter().map(|s| (*s).to_string()).collect(),
        rows: rows
            .iter()
            .map(|row| row.iter().map(|c| (*c).to_string()).collect())
            .collect(),
    };
    assert_eq!(got, expected, "query: {sql}");
}

pub fn err(sql: &str, needle: &str) {
    let e = run(sql).expect_err(&format!("expected error for: {sql}"));
    assert!(e.contains(needle), "query: {sql}\nerror: {e}");
}

pub fn fails(sql: &str) {
    assert!(run(sql).is_err(), "expected error for: {sql}");
}
