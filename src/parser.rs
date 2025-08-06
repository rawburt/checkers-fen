use crate::{
    fen::{Color, Fen, Piece},
    tokens::Token,
};
use logos::Logos;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ParserError {
    #[error("Expected color token, found {0:?}")]
    InvalidColor(Token),
    #[error("Expected piece token, found {0:?}")]
    InvalidPiece(Token),
    #[error("Expected square after King, found {0:?}")]
    KingMissingSquare(Token),
    #[error("Expected {{expected:?}}, found {{found:?}}")]
    UnexpectedToken { expected: Token, found: Token },
    #[error("Expected end of input")]
    ExpectedEof,
    #[error("Unexpected end of input")]
    UnexpectedEof,
    #[error("Lexing error")]
    LexingError,
}

pub struct Parser<'a> {
    lexer: logos::Lexer<'a, Token>,
    peek: Option<Token>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        let lexer = Token::lexer(input);
        Parser { lexer, peek: None }
    }

    pub fn parse(&mut self) -> Result<Fen, ParserError> {
        self.bump()?;

        let turn = self.parse_color()?;
        self.expect(Token::Colon)?;

        match self.advance()? {
            Token::White => {
                let white_pieces = self.parse_pieces()?;
                self.expect(Token::Colon)?;
                self.expect(Token::Black)?;
                let black_pieces = self.parse_pieces()?;
                self.expect_eof()?;

                Ok(Fen {
                    turn,
                    black_pieces,
                    white_pieces,
                })
            }
            Token::Black => {
                let black_pieces = self.parse_pieces()?;
                self.expect(Token::Colon)?;
                self.expect(Token::White)?;
                let white_pieces = self.parse_pieces()?;
                self.expect_eof()?;

                Ok(Fen {
                    turn,
                    black_pieces,
                    white_pieces,
                })
            }
            _ => {
                return Err(ParserError::UnexpectedToken {
                    expected: Token::White,
                    found: self.peek.take().unwrap(),
                })
            }
        }
    }

    fn parse_color(&mut self) -> Result<Color, ParserError> {
        let token = self.advance()?;
        match token {
            Token::Black => Ok(Color::Black),
            Token::White => Ok(Color::White),
            _ => Err(ParserError::InvalidColor(token)),
        }
    }

    fn parse_pieces(&mut self) -> Result<Vec<Piece>, ParserError> {
        let mut pieces = Vec::new();
        loop {
            let piece = self.parse_piece()?;
            pieces.push(piece);
            self.bump()?;
            if self.peek == Some(Token::Comma) {
                self.advance()?;
            } else {
                break;
            }
        }
        Ok(pieces)
    }

    fn parse_piece(&mut self) -> Result<Piece, ParserError> {
        let token = self.advance()?;
        match token {
            Token::Square(sq) => Ok(Piece::Pawn(sq)),
            Token::King => {
                let next_token = self.advance()?;
                if let Token::Square(sq) = next_token {
                    Ok(Piece::King(sq))
                } else {
                    Err(ParserError::KingMissingSquare(next_token))
                }
            }
            _ => Err(ParserError::InvalidPiece(token)),
        }
    }

    fn expect(&mut self, expected: Token) -> Result<(), ParserError> {
        let token = self.advance()?;
        if token == expected {
            Ok(())
        } else {
            Err(ParserError::UnexpectedToken {
                expected,
                found: token,
            })
        }
    }

    fn expect_eof(&mut self) -> Result<(), ParserError> {
        if self.peek.is_none() {
            Ok(())
        } else {
            Err(ParserError::ExpectedEof)
        }
    }

    fn advance(&mut self) -> Result<Token, ParserError> {
        if self.peek.is_none() {
            self.bump()?;
        }
        self.peek.take().ok_or(ParserError::UnexpectedEof)
    }

    fn bump(&mut self) -> Result<(), ParserError> {
        let token = self.lexer.next();
        match token {
            Some(Ok(t)) => {
                self.peek = Some(t);
                Ok(())
            }
            Some(Err(_)) => Err(ParserError::LexingError),
            None => {
                self.peek = None;
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_fen() {
        let input = "B:W18,24,27,28,K10,K15:B12,16,20,K22,K25,K29";
        let mut parser = Parser::new(input);
        let fen = parser.parse().unwrap();
        assert_eq!(fen.turn, Color::Black);
        assert_eq!(
            fen.black_pieces,
            vec![
                Piece::Pawn(12),
                Piece::Pawn(16),
                Piece::Pawn(20),
                Piece::King(22),
                Piece::King(25),
                Piece::King(29),
            ]
        );
        assert_eq!(
            fen.white_pieces,
            vec![
                Piece::Pawn(18),
                Piece::Pawn(24),
                Piece::Pawn(27),
                Piece::Pawn(28),
                Piece::King(10),
                Piece::King(15),
            ]
        );
    }

    #[test]
    fn test_valid_fen_order_irrelevant() {
        let input = "B:B12,16,20,K22,K25,K29:W18,24,27,28,K10,K15";
        let mut parser = Parser::new(input);
        let fen = parser.parse().unwrap();
        assert_eq!(fen.turn, Color::Black);
        assert_eq!(
            fen.black_pieces,
            vec![
                Piece::Pawn(12),
                Piece::Pawn(16),
                Piece::Pawn(20),
                Piece::King(22),
                Piece::King(25),
                Piece::King(29),
            ]
        );
        assert_eq!(
            fen.white_pieces,
            vec![
                Piece::Pawn(18),
                Piece::Pawn(24),
                Piece::Pawn(27),
                Piece::Pawn(28),
                Piece::King(10),
                Piece::King(15),
            ]
        );
    }
}
