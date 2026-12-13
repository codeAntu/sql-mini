use sql_mini::tokenize_query;

const QUERY: &str = "SELECT name, age FROM user WHERE age > 30 ORDER BY age";

fn main() {
    match tokenize_query(QUERY) {
        Ok(tokens) => {
            for token in tokens {
                println!("{:?}", token);
            }
        }
        Err(e) => eprintln!("error: {:?}", e),
    }
}
