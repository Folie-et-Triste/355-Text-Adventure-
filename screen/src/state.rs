/// The presentation of one location on the map.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cell {
    #[default]
    Unknown,
    Explored,
    Player,
}

/// A rectangular map, stored in row-major order.
#[derive(Clone, Debug)]
pub struct Grid {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0, "grid dimensions must be positive");
        let len = width
            .checked_mul(height)
            .expect("grid dimensions are too large");
        Self {
            width,
            height,
            cells: vec![Cell::Unknown; len],
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }
    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Option<Cell> {
        if x < self.width && y < self.height {
            Some(self.cells[y * self.width + x])
        } else {
            None
        }
    }

    /// Returns false if the coordinates are outside the grid.
    pub fn set(&mut self, x: usize, y: usize, cell: Cell) -> bool {
        if x >= self.width || y >= self.height {
            return false;
        }
        self.cells[y * self.width + x] = cell;
        true
    }
}

/// Data displayed by the screen. It contains no game rules.
#[derive(Clone, Debug)]
pub struct ScreenState {
    health: u8,
    pub grid: Grid,
    /// Names of the items currently displayed in the inventory panel.
    pub inventory: Vec<String>,
    command_input: String,
}

impl ScreenState {
    /// Text currently being edited by the player.
    pub fn command_input(&self) -> &str {
        &self.command_input
    }

    pub(crate) fn command_input_mut(&mut self) -> &mut String {
        &mut self.command_input
    }

    pub fn health(&self) -> u8 {
        self.health
    }

    /// Sets displayed health, clamped to the 0–100 scale.
    pub fn set_health(&mut self, health: i32) {
        self.health = health.clamp(0, 100) as u8;
    }
}

impl Default for ScreenState {
    fn default() -> Self {
        Self {
            health: 100,
            grid: Grid::new(5, 5),
            inventory: Vec::new(),
            command_input: String::new(),
        }
    }
}
