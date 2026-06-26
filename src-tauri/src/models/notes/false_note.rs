
//三方
use serde::{Deserialize, Serialize};

//父模块,super代表notes
use super::Note;
use super::FileHeader;

pub struct FalseNote{
    pub note: Note,
    pub file_header: Option<FileHeader>
}

impl FalseNote{
    pub fn new(name:String, author:String)->Self{
        Self{
            note: Note::new(
                name,
                author,
                "FALSENOTE".to_string()
            ),
            file_header: None
        }
    }
}
