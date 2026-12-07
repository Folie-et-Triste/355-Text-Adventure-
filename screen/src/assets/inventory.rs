/// Items carried by a player. Duplicate names represent separate items.
#[derive(Debug, Default)]
pub struct Inventory {
    items: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::Inventory;
    use crate::ScreenState;

    #[test]
    fn tracks_items_and_removes_only_one_duplicate() {
        let mut inventory = Inventory::new();
        assert!(inventory.is_empty());
        inventory.add_item("Key".into());
        inventory.add_item("Key".into());
        inventory.add_item("Torch".into());
        assert_eq!(inventory.len(), 3);
        assert!(inventory.remove_item("Key"));
        assert!(inventory.contains("Key"));
        assert!(!inventory.remove_item("Sword"));
        assert_eq!(inventory.list_items(), &["Key", "Torch"]);

        let mut screen = ScreenState::default();
        screen.set_inventory(&inventory);
        assert_eq!(screen.inventory, ["Key", "Torch"]);
    }
}

impl Inventory {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_item(&mut self, item: String) {
        self.items.push(item);
    }

    /// Removes the first matching item, returning whether one was found.
    pub fn remove_item(&mut self, item: &str) -> bool {
        if let Some(pos) = self.items.iter().position(|x| x == item) {
            self.items.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn list_items(&self) -> &[String] {
        &self.items
    }

    pub fn contains(&self, item: &str) -> bool {
        self.items.iter().any(|name| name == item)
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}
