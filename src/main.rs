use sql_mini::{execute_query, parse_query, tokenize_query};

const QUERY: &str = "SELECT *  FROM users WHERE age > 30 ORDER BY age";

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


    println!("{query:#?}");

    match execute_query(&query) {
        Ok(result) => println!("{result:#?}"),
        Err(e) => eprintln!("execute error: {e}"),
    }
}
