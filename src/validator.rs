use crate::fen::{Color, Fen};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Invalid square for black pieces")]
    InvalidBlackSquare,
    #[error("Invalid square for white pieces")]
    InvalidWhiteSquare,
    #[error("Duplicate square found")]
    DuplicateSquare,
    #[error("No pieces for color: {0}")]
    NoPiecesForColor(Color),
}

pub fn validate(fen: &Fen) -> Result<(), ValidationError> {
    // requires valid squares 1-32
    for piece in &fen.black_pieces {
        if piece.square() < 1 || piece.square() > 32 {
            return Err(ValidationError::InvalidBlackSquare);
        }
    }
    for piece in &fen.white_pieces {
        if piece.square() < 1 || piece.square() > 32 {
            return Err(ValidationError::InvalidWhiteSquare);
        }
    }
    // requires no repeat squares
    let mut squares = std::collections::HashSet::new();
    for piece in &fen.black_pieces {
        if !squares.insert(piece.square()) {
            return Err(ValidationError::DuplicateSquare);
        }
    }
    for piece in &fen.white_pieces {
        if !squares.insert(piece.square()) {
            return Err(ValidationError::DuplicateSquare);
        }
    }
    // requires at least one square for each color
    if fen.black_pieces.is_empty() {
        return Err(ValidationError::NoPiecesForColor(Color::Black));
    }
    if fen.white_pieces.is_empty() {
        return Err(ValidationError::NoPiecesForColor(Color::White));
    }
    Ok(())
}
