use sql_mini::{execute_query, parse_query, tokenize_query};

const QUERY: &str = "SELECT name, age , city  FROM users WHERE age > 85 ORDER BY age";

fn main() {
    let tokens = match tokenize_query(QUERY) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("tokenize error: {e:?}");
            return;
        }
    };

    let query = match parse_query(tokens) {
        Ok(q) => q,
        Err(e) => {
            eprintln!("parse error: {e}");
            return;
        }
    };


    println!("query:\n{QUERY}\n");
    println!("parsed:\n{query:#?}\n");

    match execute_query(&query) {
        Ok(result) => println!("result:\n{result:#?}"),
        Err(e) => eprintln!("execute error: {e}"),
    }
}
