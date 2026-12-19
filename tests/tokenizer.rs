use sql_mini::*;

fn tok(q: &str) -> Vec<Token> {
    tokenize_query(q).expect("expected Ok tokens")
}

fn err(q: &str) -> SqlError {
    tokenize_query(q).expect_err("expected Err")
}

#[test]
fn basic_select() {
    assert_eq!(
        tok("SELECT name FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn star() {
    assert_eq!(
        tok("SELECT * FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Star,
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn multiple_columns() {
    assert_eq!(
        tok("SELECT name, age FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Comma,
            Token::Identifier("age".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn keywords_case_insensitive_lower() {
    assert_eq!(
        tok("select NAME from people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("NAME".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn keywords_case_insensitive_mixed() {
    assert_eq!(
        tok("SeLeCt name FrOm people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn identifiers_case_sensitive() {
    assert_eq!(
        tok("SELECT Age FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("Age".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn order_by_two_keywords() {
    assert_eq!(
        tok("SELECT name FROM people.csv ORDER BY age"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
            Token::Keyword(Keyword::Order),
            Token::Keyword(Keyword::By),
            Token::Identifier("age".into()),
        ]
    );
}

#[test]
fn op_greater_than() {
    assert_eq!(
        tok("WHERE age > 30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::GreaterThan),
            Token::Number(30.0),
        ]
    );
}

    #[test]
    fn op_greater_or_equal() {
        assert_eq!(
            tok("WHERE age >= 30"),
            vec![
                Token::Keyword(Keyword::Where),
                Token::Identifier("age".into()),
                Token::Operator(Operator::GreaterOrEqual),
                Token::Number(30.0),
            ]
        );
    }

#[test]
fn op_less_than() {
    assert_eq!(
        tok("WHERE age < 30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::LessThan),
            Token::Number(30.0),
        ]
    );
}

    #[test]
    fn op_less_or_equal() {
        assert_eq!(
            tok("WHERE age <= 30"),
            vec![
                Token::Keyword(Keyword::Where),
                Token::Identifier("age".into()),
                Token::Operator(Operator::LessOrEqual),
                Token::Number(30.0),
            ]
        );
    }

#[test]
fn op_equal() {
    assert_eq!(
        tok("WHERE age = 30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::Equal),
            Token::Number(30.0),
        ]
    );
}

#[test]
fn operator_without_spaces() {
    assert_eq!(
        tok("WHERE age>30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::GreaterThan),
            Token::Number(30.0),
        ]
    );
}

#[test]
fn number_integer() {
    assert_eq!(
        tok("WHERE age = 30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::Equal),
            Token::Number(30.0),
        ]
    );
}

#[test]
fn number_float() {
    assert_eq!(
        tok("WHERE score = 3.5"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("score".into()),
            Token::Operator(Operator::Equal),
            Token::Number(3.5),
        ]
    );
}

#[test]
fn dotted_file_name_one_identifier() {
    assert_eq!(
        tok("FROM my.data.csv"),
        vec![
            Token::Keyword(Keyword::From),
            Token::Identifier("my.data.csv".into()),
        ]
    );
}

#[test]
fn string_literal() {
    assert_eq!(
        tok("WHERE city = 'Lisbon'"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("city".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("Lisbon".into()),
        ]
    );
}

#[test]
fn string_with_spaces() {
    assert_eq!(
        tok("WHERE name = 'Ada Lovelace'"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("name".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("Ada Lovelace".into()),
        ]
    );
}

#[test]
fn empty_string() {
    assert_eq!(
        tok("WHERE name = ''"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("name".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("".into()),
        ]
    );
}

#[test]
fn keyword_inside_string_not_keyword() {
    assert_eq!(
        tok("WHERE city = 'FROM Oslo'"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("city".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("FROM Oslo".into()),
        ]
    );
}

#[test]
fn unterminated_string() {
    assert_eq!(err("WHERE city = 'Lisbon"), SqlError::UnterminatedString);
}

#[test]
fn reserved_word_as_column_still_keyword() {
    assert_eq!(
        tok("SELECT order FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Keyword(Keyword::Order),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn whitespace_tabs_newlines() {
    assert_eq!(
        tok("SELECT   name\tFROM\npeople.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn full_query() {
    assert_eq!(
        tok("SELECT name, age FROM people.csv WHERE age > 30 ORDER BY age"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Comma,
            Token::Identifier("age".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::GreaterThan),
            Token::Number(30.0),
            Token::Keyword(Keyword::Order),
            Token::Keyword(Keyword::By),
            Token::Identifier("age".into()),
        ]
    );
}

#[test]
fn empty_input() {
    assert_eq!(tok(""), Vec::<Token>::new());
}

#[test]
fn unknown_character_bang() {
    assert_eq!(
        err("SELECT name FROM people.csv WHERE age ! 30"),
        SqlError::UnexpectedChar('!')
    );
}

#[test]
fn missing_spaces_around_commas() {
    assert_eq!(
        tok("SELECT name,age FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Comma,
            Token::Identifier("age".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn whitespace_only() {
    assert_eq!(tok("  \t\n\r  "), Vec::<Token>::new());
}

#[test]
fn leading_and_trailing_whitespace() {
    assert_eq!(
        tok("  SELECT name FROM people.csv  "),
        tok("SELECT name FROM people.csv")
    );
}

#[test]
fn crlf_is_whitespace() {
    assert_eq!(
        tok("SELECT\r\nname\rFROM people.csv"),
        tok("SELECT name FROM people.csv")
    );
}

#[test]
fn op_not_equal() {
    assert_eq!(
        tok("WHERE age != 30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::NotEqual),
            Token::Number(30.0),
        ]
    );
}

#[test]
fn operators_without_spaces() {
    assert_eq!(
        tok("WHERE age>=30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::GreaterOrEqual),
            Token::Number(30.0),
        ]
    );
    assert_eq!(
        tok("WHERE age<=30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::LessOrEqual),
            Token::Number(30.0),
        ]
    );
    assert_eq!(
        tok("WHERE age!=30"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::NotEqual),
            Token::Number(30.0),
        ]
    );
}

#[test]
fn bang_at_end_is_error() {
    assert_eq!(err("WHERE age !"), SqlError::UnexpectedChar('!'));
}

#[test]
fn star_glued_to_keywords() {
    assert_eq!(
        tok("SELECT*FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Star,
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn keyword_prefix_is_identifier() {
    assert_eq!(
        tok("SELECTED"),
        vec![Token::Identifier("SELECTED".into())]
    );
}

#[test]
fn double_quoted_string() {
    assert_eq!(
        tok(r#"WHERE city = "Lisbon""#),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("city".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("Lisbon".into()),
        ]
    );
}

#[test]
fn unterminated_double_quoted_string() {
    assert_eq!(err(r#"WHERE city = "Lisbon"#), SqlError::UnterminatedString);
}

#[test]
fn unterminated_empty_string() {
    assert_eq!(err("WHERE name = '"), SqlError::UnterminatedString);
}

#[test]
fn opposite_quote_stays_inside_string() {
    assert_eq!(
        tok(r#"WHERE name = 'Ada "Lovelace"'"#),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("name".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit(r#"Ada "Lovelace""#.into()),
        ]
    );
}

#[test]
fn string_then_identifier_no_space() {
    assert_eq!(
        tok("WHERE city='Lisbon'x"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("city".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("Lisbon".into()),
            Token::Identifier("x".into()),
        ]
    );
}

#[test]
fn string_keeps_inner_spaces_and_ops() {
    assert_eq!(
        tok("WHERE note = 'age > 30'"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("note".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("age > 30".into()),
        ]
    );
}

#[test]
fn adjacent_strings() {
    assert_eq!(
        tok("WHERE name = 'Ada''Lovelace'"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("name".into()),
            Token::Operator(Operator::Equal),
            Token::StringLit("Ada".into()),
            Token::StringLit("Lovelace".into()),
        ]
    );
}

#[test]
fn number_zero_and_fraction() {
    assert_eq!(tok("0"), vec![Token::Number(0.0)]);
    assert_eq!(tok("0.5"), vec![Token::Number(0.5)]);
}

#[test]
fn leading_dot_is_number() {
    assert_eq!(tok(".5"), vec![Token::Number(0.5)]);
}

#[test]
fn extra_dot_is_identifier() {
    assert_eq!(tok("3.5.1"), vec![Token::Identifier("3.5.1".into())]);
}

#[test]
fn digit_then_letters_is_identifier() {
    assert_eq!(tok("30age"), vec![Token::Identifier("30age".into())]);
}

#[test]
fn negative_integer() {
    assert_eq!(tok("-30"), vec![Token::Number(-30.0)]);
}

#[test]
fn negative_float() {
    assert_eq!(tok("-3.5"), vec![Token::Number(-3.5)]);
}

#[test]
fn negative_after_operator() {
    assert_eq!(
        tok("WHERE age > -5"),
        vec![
            Token::Keyword(Keyword::Where),
            Token::Identifier("age".into()),
            Token::Operator(Operator::GreaterThan),
            Token::Number(-5.0),
        ]
    );
}

#[test]
fn hyphen_inside_identifier() {
    assert_eq!(
        tok("first-name"),
        vec![Token::Identifier("first-name".into())]
    );
}

#[test]
fn lone_minus_is_identifier() {
    assert_eq!(tok("-"), vec![Token::Identifier("-".into())]);
}

#[test]
fn underscore_identifier() {
    assert_eq!(
        tok("SELECT first_name FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("first_name".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn double_comma() {
    assert_eq!(
        tok("SELECT name,,age FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name".into()),
            Token::Comma,
            Token::Comma,
            Token::Identifier("age".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}

#[test]
fn semicolon_glues_to_identifier() {
    assert_eq!(
        tok("SELECT name; FROM people.csv"),
        vec![
            Token::Keyword(Keyword::Select),
            Token::Identifier("name;".into()),
            Token::Keyword(Keyword::From),
            Token::Identifier("people.csv".into()),
        ]
    );
}
