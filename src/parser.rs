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
    StringLit(String),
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

    let mut filter = None;
    if matches!(tokens.peek(), Some(Token::Keyword(Keyword::Where))) {
        tokens.next();
        filter = Some(parse_condition(&mut tokens)?);
    }

    let mut order_by = None;
    if matches!(tokens.peek(), Some(Token::Keyword(Keyword::Order))) {
        tokens.next();
        order_by = Some(parse_order_by(&mut tokens)?);
    }
    if !tokens.peek().is_none() {
        return Err(format!("expected end of query, got {:?}", tokens.peek()));
    }

    Ok(Query {
        select,
        table,
        filter,
        order_by,
    })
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
    if matches!(tokens.peek(), Some(Token::Star)) {
        tokens.next();
        return Ok(Projection::All);
    }

    let mut columns = Vec::new();

    loop {
        match tokens.next() {
            Some(Token::Identifier(id)) => columns.push(id),
            other => return Err(format!("expected identifier, got {:?}", other)),
        }

        match tokens.peek() {
            Some(Token::Comma) => {
                tokens.next();
            }
            _ => break,
        }
    }
    Ok(Projection::Columns(columns))
}

fn get_table_name(tokens: &mut Peekable<IntoIter<Token>>) -> Result<String, String> {
    match tokens.next() {
        Some(Token::Identifier(id)) => Ok(id),
        Some(token) => Err(format!("expected identifier, got {:?}", token)),
        None => Err("expected identifier, got end of query".into()),
    }
}

pub fn parse_condition(tokens: &mut Peekable<IntoIter<Token>>) -> Result<Condition, String> {
    let left;
    match tokens.next() {
        Some(Token::Identifier(id)) => left = id,
        Some(token) => return Err(format!("expected identifier, got {:?}", token)),
        None => return Err(format!("expected identifier, got end of query")),
    }

    let operator: Operator;
    match tokens.next() {
        Some(Token::Operator(op)) => operator = op,
        Some(token) => return Err(format!("expected operator, got {:?}", token)),
        None => return Err(format!("expected operator, got end of query")),
    }

    let right: Value;
    match tokens.next() {
        Some(Token::Number(num)) => right = Value::Number(num),
        Some(Token::StringLit(text)) => right = Value::StringLit(text),
        Some(token) => return Err(format!("expected number or text, got {:?}", token)),
        None => return Err(format!("expected number or text, got end of query")),
    }

    Ok(Condition {
        column: left,
        op: operator,
        value: right,
    })
}

fn parse_order_by(tokens: &mut Peekable<IntoIter<Token>>) -> Result<String, String> {
    expect_keyword(tokens, Keyword::By)?;
    match tokens.next() {
        Some(Token::Identifier(id)) => Ok(id),
        Some(token) => Err(format!("expected identifier, got {:?}", token)),
        None => Err("expected identifier, got end of query".into()),
    }
}
