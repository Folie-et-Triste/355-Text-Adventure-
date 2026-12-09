

pub struct Room {
    desc: String,
    map_pos: (usize, usize),
    name: String,
    pub objects: Vec<&'static str>,
}