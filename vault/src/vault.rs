use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Item {
    pub name: String,
    pub size: u32,
}

#[derive(Debug, Clone)]
pub struct Cell {
    pub items: Vec<Item>,
    pub capacity: u32,
    pub used_space: u32,
}

#[derive(Debug)]
pub enum CellError {
    Full,
}

impl Cell {
    pub fn new(capacity: u32) -> Self {
        Self {
            items: Vec::new(),
            capacity,
            used_space: 0,
        }
    }

    pub fn put_item(&mut self, item: Item) -> Result<(), CellError> {
        if self.used_space + item.size > self.capacity {
            return Err(CellError::Full);
        } 
        self.used_space += item.size;
        self.items.push(item);
        Ok(())
    }

    pub fn list_items(self) -> Option<String> {
        if self.items.is_empty() {
            None
        } else {
            let descriptions: Vec<String> = self
                .items
                .iter()
                .map(|i| format!("{}({})", i.name, i.size))
                .collect();
            Some(
                format!("Items: {} | used: {}/{}\n",
                    descriptions.join(", "),
                    self.used_space,
                    self.capacity)
            )
        } 
    } 
}

pub struct Vault {
    cells: HashMap<u32, Cell>,
    capacity: u32,
}

#[derive(Debug)]
pub enum VaultError {
    VaultFull,
    CellFull,
    CellNotFound,
}

impl Vault {
    pub fn new(capacity: u32) -> Self {
        Self {
            cells: HashMap::new(),
            capacity,
        }
    }

    
}
