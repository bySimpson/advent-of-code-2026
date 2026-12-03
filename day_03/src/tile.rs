
#[derive(PartialOrd, PartialEq, Copy, Clone, Eq, Hash, Debug, Ord)]
pub enum Tile {
    Tree,
    Ground
}

impl Tile {
    pub fn from_char(c: &char) -> Tile {
        match c {
            '.' => Tile::Ground,
            '#' => Tile::Tree,
            _ => panic!("Unknown char")
        }
    }
}