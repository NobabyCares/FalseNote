
use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct NoteTag{
    pub tag_id:u32,
    pub note_id:u32,
        //node(节点)和note（笔记）公用，type分别
    pub tag_type: String

}


impl NoteTag{
    pub fn new(tag_id:u32, note_id:u32, tag_type: String) -> Self{
        Self{
            tag_id:tag_id,
            note_id: note_id,
            tag_type: tag_type
        }
    }

    ///前段调用
    pub fn add_note_tag(note_id:u32, tag_id:u32) -> Result<(),String>{
        todo!();
    }


}


