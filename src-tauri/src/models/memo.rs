use std::collections::HashSet;
use chrono::{NaiveDate,Utc};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Memo{
    pub id:u32,
    pub date: NaiveDate,
    pub items: HashSet<u32>,
}

impl Memo{

    pub fn new() -> Self{
        Self{
            id: 0,
            date:Utc::now().date_naive(),
            items: HashSet::new()
        }
    }

    ///添加列表
    pub fn add_item(&mut self, id: u32){
        self.items.insert(id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_new() {
        let todo = Memo::new();
        
        assert_eq!(todo.id, 0);
    }

    #[test]
    fn test_add_item() {
        let mut todo = Memo::new();
        
        todo.add_item(1);
        todo.add_item(2);
        todo.add_item(3);
        assert_eq!(todo.items.len(), 3);
    }
    #[test]
    fn test_date_is_today() {
        let todo = Memo::new();
        let today = Utc::now().date_naive();
        
        assert_eq!(todo.date, today);
    }
}
