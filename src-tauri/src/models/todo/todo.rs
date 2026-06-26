use serde::{Deserialize,Serialize};
use chrono::{NaiveDate,Utc};

mod task
use task::Task;

#[derive(Debug,Clone,Deserialize,Serialize)]
pub struct Todo{
    pub node_id:u32,
    pub date:NaiveDate,
    pub status: Task,
}

impl Todo{
    pub fn new(node_id:u32) -> Self{
        Self{
            node_id: node_id,
            date:Utc::now().date_naive(),
            status: Task::new()
        }
    }

    ///改变状态
    pub fn change_status(&mut self, status:TaskStatus, start:DateTime<Utc>, end:DateTime<Utc>){
        self.status.change_status(status,start,end);
    }
}
