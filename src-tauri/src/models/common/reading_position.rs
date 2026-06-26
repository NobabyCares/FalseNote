use crate::models::node;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
// 阅读位置
pub struct ReadingPosition{
    pub node_id:u32,
    //位置信息，与node_type不一定都相同，比如漫画folder,这里记录媒体comic
    pub pos_type:String,
    //pdf是页码，epub是cfi,不同
    pub pos_value:String,
    //存储额外的信息，比如漫画的缩放等
    pub extra:String,
    //总页数
    pub total:u32, 
}

impl ReadingPosition{
    pub fn new(node_id:u32, pos_type:String) -> Self{
        Self{
            node_id: node_id,
            pos_type: pos_type,
            pos_value: String::new(),
            extra: "{}".to_string(),
            total: 0
        }
    }

}
