use logos::Logos;

#[derive(Logos, Debug, PartialEq, Eq)]
pub enum Token {
    #[token("B")]
    Black,
    #[token("W")]
    White,
    #[token("K")]
    King,
    #[regex(r"[1-9][0-9]?", |lex| lex.slice().parse::<u8>().unwrap())]
    Square(u8),
    #[token(":")]
    Colon,
    #[token(",")]
    Comma,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_fen() {
        let input = "B:W18,24,27,28,K10,K15:B12,16,20,K22,K25,K29";
        let mut lex = Token::lexer(input);
        assert_eq!(lex.next(), Some(Ok(Token::Black)));
        assert_eq!(lex.next(), Some(Ok(Token::Colon)));
        assert_eq!(lex.next(), Some(Ok(Token::White)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(18))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(24))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(27))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(28))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::King)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(10))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::King)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(15))));
        assert_eq!(lex.next(), Some(Ok(Token::Colon)));
        assert_eq!(lex.next(), Some(Ok(Token::Black)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(12))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(16))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(20))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::King)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(22))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::King)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(25))));
        assert_eq!(lex.next(), Some(Ok(Token::Comma)));
        assert_eq!(lex.next(), Some(Ok(Token::King)));
        assert_eq!(lex.next(), Some(Ok(Token::Square(29))));
        assert_eq!(lex.next(), None);
    }
}
