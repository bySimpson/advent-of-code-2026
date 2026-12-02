#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Waypoint {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5
}

impl Waypoint {
    pub fn from_char(c: char) -> Waypoint {
        match c {
            'r' => Waypoint::Red,
            'o' => Waypoint::Orange,
            'y' => Waypoint::Yellow,
            'g' => Waypoint::Green,
            'b' => Waypoint::Blue,
            'v' => Waypoint::Violet,
            _ => panic!()
        }
    }

    pub fn from_u32(n: u32) -> Waypoint {
        match n {
            0 => Waypoint::Red,
            1 => Waypoint::Orange,
            2 => Waypoint::Yellow,
            3 => Waypoint::Green,
            4 => Waypoint::Blue,
            5 => Waypoint::Violet,
            _ => panic!()
        }
    }

    pub fn travel_to(&self, dest: &Waypoint) -> u32 {
        let c_pos = *self as u32;
        let to_pos = *dest as u32;
        let mut distance = 0;

        if c_pos > to_pos {
            distance = 6 - c_pos + to_pos;
        } else if c_pos == to_pos {
            distance = 6;
        } else {
            distance = distance + to_pos - c_pos;
        }
        distance
    }

    pub fn get_waypoint_at_distance(&self, distance: u32) -> Waypoint {
        if distance == 6 {
            return self.clone();
        }
        Waypoint::from_u32((*self as u32 + distance) % 6)
    }
}