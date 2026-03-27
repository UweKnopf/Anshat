

enum Players {
    Red,
    Blue,
    Neutral,
}

struct Coordinates {
    x: u16,
    y: u16, 
}

struct Hexagon {
    position: Coordinates,
    owner: Players,
}

struct HexMap {
    hexagons: Vec<Hexagon>,
}

impl HexMap {
    pub fn create_empty_hexmap(x_size: u16, y_size: u16) -> Self {
        let mut v = Vec::new();
        for x in 0..x_size {
            for y in 0..y_size {
                v.push(Hexagon {position: Coordinates { x, y }, owner: Players::Neutral});
            }
        }
        return HexMap { hexagons: v }
    }
}

fn main() {
    println!("Hello, world!");

    HexMap::create_empty_hexmap(10,10);
}