use std::iter::Peekable;
use std::vec::IntoIter;

use sql_mini::{Keyword, Operator, Token, tokenize_query};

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

enum Projection {
    All,
    Columns(Vec<String>),
}

enum Value {
    Number(f64),
    Text(String),
}

struct Condition {
    column: String,
    op: Operator,
    value: Value,
}

struct Query {
    select: Projection,
    table: String,
    filter: Option<Condition>,
    order_by: Option<String>,
}
  


fn parse_query(tokens: Vec<Token>) -> Result<Query, String> {

    let mut _tokens = tokens.into_iter().peekable();
    expect_keyword(&mut _tokens, Keyword::Select)?;




    todo!()
}


fn expect_keyword(tokens: &mut Peekable<IntoIter<Token>>, keyword: Keyword) -> Result<(), String> {
    match tokens.next() {
        Some(Token::Keyword(k)) if k == keyword => Ok(()),
        Some(token) => Err(format!("expected {:?}, got {:?}", keyword, token)),
        None => Err(format!("expected {:?}, got end of query", keyword)),
    }
}