use std::iter::Peekable;
use std::vec::IntoIter;

use crate::{Keyword, Operator, Token};

#[derive(Debug, PartialEq)]
pub enum Projection {
    All,
    Columns(Vec<String>),
}

#[derive(Debug, PartialEq)]
pub enum Value {
    Number(f64),
    Text(String),
}

#[derive(Debug, PartialEq)]
pub struct Condition {
    pub column: String,
    pub op: Operator,
    pub value: Value,
}

#[derive(Debug, PartialEq)]
pub struct Query {
    pub select: Projection,
    pub table: String,
    pub filter: Option<Condition>,
    pub order_by: Option<String>,
}

pub fn parse_query(tokens: Vec<Token>) -> Result<Query, String> {
    let mut tokens = tokens.into_iter().peekable();

    expect_keyword(&mut tokens, Keyword::Select)?;
    let select = parse_projection(&mut tokens)?;

    expect_keyword(&mut tokens, Keyword::From)?;
    let table = get_table_name(&mut tokens)?;

     match tokens.next() {
        Some(Token::Keyword(Keyword::Where)) => {
            let filter = parse_condition(&mut tokens)?;
        }
        Some(Token::Keyword(Keyword::OrderBy)) => {
            let order_by = parse_order_by(&mut tokens)?;
        }
        _ => (),
    }

    Ok(Query { select, table, filter, order_by })
}

pub fn expect_keyword(
    tokens: &mut Peekable<IntoIter<Token>>,
    keyword: Keyword,
) -> Result<(), String> {
    match tokens.next() {
        Some(Token::Keyword(k)) if k == keyword => Ok(()),
        Some(token) => Err(format!("expected {:?}, got {:?}", keyword, token)),
        None => Err(format!("expected {:?}, got end of query", keyword)),
    }
}

pub fn parse_projection(tokens: &mut Peekable<IntoIter<Token>>) -> Result<Projection, String> {
    let mut columns = Vec::new();

    loop {
        match tokens.peek() {
            Some(Token::Star) => {
                tokens.next();
                return Ok(Projection::All);
            }
            Some(Token::Identifier(id)) => {
                columns.push(id.clone());
                tokens.next();
            }
            Some(Token::Comma) => {
                tokens.next();
            }
            _ => break,
        }
    }

    if columns.is_empty() {
        return Ok(Projection::All);
    }

    Ok(Projection::Columns(columns))
}

//  get table name  


fn get_table_name(tokens: &mut Peekable<IntoIter<Token>>) -> Result<String, String> {
    match tokens.next() {
        Some(Token::Identifier(id)) => Ok(id),
        Some(token) => Err(format!("expected identifier, got {:?}", token)),
        None => Err(format!("expected identifier, got end of query")),
    }
}


fn parse_condition(tokens: &mut Peekable<IntoIter<Token>>) -> Result<Condition, String> {
     
     






}