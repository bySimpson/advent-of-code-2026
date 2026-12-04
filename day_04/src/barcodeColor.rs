#[derive(Debug, Copy, Clone, Ord, PartialOrd, Eq, PartialEq, Hash)]
pub enum BarcodeColor {
    Any = 0,
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6
}

impl BarcodeColor {
    pub fn from_char(c: &char) -> Self {
        match c {
            '?' => BarcodeColor::Any,
            'r' => BarcodeColor::Red,
            'o' => BarcodeColor::Orange,
            'y' => BarcodeColor::Yellow,
            'g' => BarcodeColor::Green,
            'b' => BarcodeColor::Blue,
            'v' => BarcodeColor::Violet,
            _ => panic!("Invalid input")
        }
    }
}