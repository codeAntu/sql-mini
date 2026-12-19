use sql_mini::{parse_query, tokenize_query};

const QUERY: &str = "SELECT name, age FROM user WHERE age > 30 ORDER BY age";

fn main() {
    match tokenize_query(QUERY) {
        Ok(tokens) => match parse_query(tokens) {
            Ok(query) => println!("{:?}", query),
            Err(e) => eprintln!("parse error: {e}"),
        },
        Err(e) => eprintln!("tokenize error: {:?}", e),
    }
}
