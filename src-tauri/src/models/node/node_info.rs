// src/models/node_core.rs
use chrono::{DateTime, Utc, Duration};
use hex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct NodeInfo {
    pub id: u32,
    //总得阅读时间
    pub total_read_minute: u64,
    //第一次阅读
    pub first_read_time: Option<DateTime<Utc>>,
    //最后一次阅读时间
    pub last_read_time: Option<DateTime<Utc>>,
    //打分
    pub score: u8,
    //描述
    pub description: Option<String>,
}

impl NodeInfo {
    pub fn new(id: u32) -> Self {
        Self {
            id: id,
            total_read_minute: 0,
            first_read_time:None,
            last_read_time: None,
            score: 0,
            description: None,
        }
   }
    /// 添加阅读时间
    pub fn add_total_read_time(&mut self, minutes: u64) {
        let now = Utc::now();
        self.total_read_minute += minutes;
        self.last_read_time = Some(now);
    }

    /// 设置描述
    pub fn set_description(&mut self, description: String) {
        self.description = Some(description);
    }

    ///设置第一次阅读时间
    pub fn set_first_time(&mut self){
        let now = Utc::now();
        self.first_read_time = Some(now);
    }
    ///打分
    pub fn change_score(&mut self,score_status:u8){
        self.score = score_status;
    }
    ///重置最后阅读时间,当第二次阅读时候，前一次阅读时间是这次阅读的开始
    pub fn reset_read_time(&mut self){
        self.first_read_time = self.last_read_time;
        self.last_read_time = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_reset_read_time(){
        let mut node = NodeInfo::new(0);
        node.set_first_time();
        node.add_total_read_time(30);
        let last = node.last_read_time;
        node.reset_read_time();
        assert_eq!(last,node.first_read_time);
    }

    #[test]
    fn test_add_read_time() {

        let mut node = NodeInfo::new(0);
        
        // 初始状态
        assert!(node.first_read_time.is_none());
        assert!(node.last_read_time.is_none());
        assert_eq!(node.score, 0);
        assert_eq!(node.id, 0);
        assert_eq!(node.total_read_minute, 0);
        
        // 添加 30 分钟阅读
        node.add_total_read_time(30);
        
        // 验证添加后
        assert_eq!(node.total_read_minute, 30);
        assert!(node.last_read_time.is_some());
        // first_read_time 需要单独调用 set_first_time 才会设置
        assert!(node.first_read_time.is_none());
    }
}
