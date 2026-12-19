#[derive(Debug, Clone, PartialEq)]
pub enum Keyword {
    Select,
    From,
    Where,
    Order,
    By,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
    GreaterThan,
    GreaterOrEqual,
    LessThan,
    LessOrEqual,
    Equal,
    NotEqual,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Keyword(Keyword),
    Identifier(String),
    Number(f64),
    Comma,
    Operator(Operator),
    StringLit(String),
    Star,
}

#[derive(Debug, PartialEq)]
pub enum SqlError {
    UnexpectedChar(char),
    UnterminatedString,
}

pub fn tokenize_query(query: &str) -> Result<Vec<Token>, SqlError> {
    let mut tokens = Vec::new();
    let mut word = String::new();
    let mut chars = query.  chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            ' ' | '\t' | '\n' | '\r' => end_word(&mut word, &mut tokens),

            ',' | '*' | '=' => {
                end_word(&mut word, &mut tokens);
                tokens.push(match c {
                    ',' => Token::Comma,
                    '*' => Token::Star,
                    _ => Token::Operator(Operator::Equal),
                });
            }

            '>' | '<' => {
                end_word(&mut word, &mut tokens);
                let with_eq = chars.next_if_eq(&'=').is_some();
                let op = match (c, with_eq) {
                    ('>', true) => Operator::GreaterOrEqual,
                    ('>', false) => Operator::GreaterThan,
                    ('<', true) => Operator::LessOrEqual,
                    _ => Operator::LessThan,
                };
                tokens.push(Token::Operator(op));
            }

            '!' => {
                end_word(&mut word, &mut tokens);
                if chars.next_if_eq(&'=').is_none() {
                    return Err(SqlError::UnexpectedChar('!'));
                }
                tokens.push(Token::Operator(Operator::NotEqual));
            }

            '"' | '\'' => {
                end_word(&mut word, &mut tokens);
                let mut text = String::new();
                loop {
                    match chars.next() {
                        Some(ch) if ch == c => break,
                        Some(ch) => text.push(ch),
                        None => return Err(SqlError::UnterminatedString),
                    }
                }
                tokens.push(Token::StringLit(text));
            }

            _ => word.push(c),
        }
    }

    end_word(&mut word, &mut tokens);
    Ok(tokens)
}

fn end_word(word: &mut String, tokens: &mut Vec<Token>) {
    if word.is_empty() {
        return;
    }
    let token = match word.to_ascii_uppercase().as_str() {
        "SELECT" => Token::Keyword(Keyword::Select),
        "FROM" => Token::Keyword(Keyword::From),
        "WHERE" => Token::Keyword(Keyword::Where),
        "ORDER" => Token::Keyword(Keyword::Order),
        "BY" => Token::Keyword(Keyword::By),
        _ => word
            .parse()
            .map(Token::Number)
            .unwrap_or_else(|_| Token::Identifier(word.clone())),
    };
    tokens.push(token);
    word.clear();
}
