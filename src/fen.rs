#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Color {
    Black,
    White,
}

impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Color::Black => write!(f, "Black"),
            Color::White => write!(f, "White"),
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Piece {
    Pawn(u8),
    King(u8),
}

impl Piece {
    pub fn square(&self) -> u8 {
        match self {
            Piece::Pawn(sq) => *sq,
            Piece::King(sq) => *sq,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Fen {
    pub turn: Color,
    pub black_pieces: Vec<Piece>,
    pub white_pieces: Vec<Piece>,
}
