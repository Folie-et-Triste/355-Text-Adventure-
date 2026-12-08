use super::inventory::Inventory;

pub struct Player {
    health: i32,
    score: i32,
    inventory: Inventory,
    pub(crate) x_position: usize,
    pub(crate) y_position: usize
}

impl Player {
    // Associated function (used like a constructor)
    pub fn new(_name: &str) -> Self {
        Self {
            health: 100,
            score: 0,
            inventory: Inventory::new(),
            x_position: 0,
            y_position: 0,
        }
    }

    pub fn position(&self) -> (usize, usize) {
        (self.x_position, self.y_position)
    }

    pub fn health(&self) -> i32 {
        self.health
    }

    pub fn score(&self) -> i32 {
        self.score
    }

    pub fn inventory(&self) -> &Inventory {
        &self.inventory
    }

    pub fn inventory_mut(&mut self) -> &mut Inventory {
        &mut self.inventory
    }

    pub fn take_damage(&mut self, amount: i32) {
        self.health -= amount;
        if self.health < 0 {
            self.health = 0;
        }
    }

    pub fn heal(&mut self, amount: i32) {
        self.health += amount;
        if self.health > 100 {
            self.health = 100;
        }
    }

    pub fn add_score(&mut self, points: i32) {
        self.score += points;
    }

    pub fn take_score(&mut self, points: i32) {
        self.score -= points;
        if self.score < 0 {
            self.score = 0;
        }
    }
}
