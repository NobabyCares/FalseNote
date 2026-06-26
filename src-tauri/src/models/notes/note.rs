
use chrono::{DateTime, Utc, Duration};
use serde::{Deserialize, Serialize};

#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct Note{
    pub id: u32,
    pub name: String,
    pub creat_at: DateTime<Utc>,
    pub author: String,
    pub note_tag: String
}

impl Note{
    pub fn new(name:String, author:String,  note_tag:String)->Self{
        Self{
            id: 0,
            name,
            author,
            creat_at: Utc::now(),
            note_tag
        }
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    use chrono::{DateTime, Utc};

    #[test]
    fn test_new(){
        let before = Utc::now();
        let note = Note::new("one".to_string(), "default".to_string(), "default".to_string());
        let after = Utc::now();
        assert_eq!(note.id, 0);
        assert_eq!(note.name, "one".to_string());
        assert_eq!(note.author, "default".to_string());
// 断言创建时间在 before 和 after 之间
    assert!(note.creat_at >= before && note.creat_at <= after);
        assert_eq!(note.note_tag, "default".to_string());

    }
}
