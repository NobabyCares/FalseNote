use chrono::{DateTime, Utc, Duration};
use serde::{Serialize, Deserialize};
#[derive(Debug, Clone, PartialEq, Serialize,Deserialize)]
pub enum TaskStatus{
    NotStarted,     // 未开始/未完成
    InProgress,     // 进行中
    Completed,      // 已完成
    Postponed,      // 推迟/延期
    Cancelled,      // 取消/无法完成/(不想完成)继续阅读浪费时间
}
impl TaskStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TaskStatus::NotStarted => "not_started",
            TaskStatus::InProgress => "in_progress",
            TaskStatus::Completed => "completed",
            TaskStatus::Postponed => "postponed",
            TaskStatus::Cancelled => "cancelled",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "in_progress" => TaskStatus::InProgress,
            "completed" => TaskStatus::Completed,
            "cancelled" => TaskStatus::Cancelled,
            "not_started" => TaskStatus::NotStarted,
            "postponed" => TaskStatus::Postponed,
            _ => TaskStatus::NotStarted,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
// 基本信息
struct TaskEntity{
    //描述
    description:Option<String>,
    //设置阅读次数
    pub read_count:u8,
    //设置阅读时间，每次完成都把起始时间和结束时间记录上
    pub read_time:Vec<(DateTime<Utc>,DateTime<Utc>)>
}

impl TaskEntity{

    pub fn new() -> Self{
        Self{
            description:None,
            read_count:0,
            read_time:Vec::new()
        }
    }

    ///添加时间和次数
    pub fn add_count(&mut self){
        self.read_count += 1;
    }

    ///添加时间
    pub fn add_time(&mut self, start:DateTime<Utc>, end:DateTime<Utc>){
        self.read_time.push((start,end));
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task{
    //数据
    pub entity:TaskEntity,
    //状态
    pub status:TaskStatus

}

impl Task{
    pub fn new()->Self{
        Self{
            entity:TaskEntity::new(),
            status:TaskStatus::NotStarted
        }
    }
    ///改变描述
    pub fn change_description(&mut self, description:String){
        self.entity.description = Some(description);
    }

    ///阅读次数增加
    fn add_read_count(&mut self, start:DateTime<Utc>, end:DateTime<Utc>){
        self.entity.add_time(start,end);
        self.entity.add_count();
    }

    ///设置状态
    pub fn change_status(&mut self, status:TaskStatus,start:DateTime<Utc>, end:DateTime<Utc>){
        match status{
            TaskStatus::Completed => {
                self.entity.add_count();
                self.entity.add_time(start,end);
            },
            TaskStatus::Cancelled => {
                self.entity.add_time(start,end);
            },
            TaskStatus::Postponed => {
                self.entity.add_time(start,end);
            },
            _ => {
            }
        }
        self.status = status;
    }
    
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn test_change_status_to_completed_records_reading() {
        let mut task = Task::new();
        let start = Utc::now();
        let end = start + Duration::minutes(30);
        
        // 初始状态
        assert_eq!(task.status, TaskStatus::NotStarted);
        assert_eq!(task.entity.read_count, 0);
        
        // 改为 Completed
        task.change_status(TaskStatus::Completed, start, end);
        
        // 验证状态改变
        assert_eq!(task.status, TaskStatus::Completed);
        // 验证阅读记录被添加
        assert_eq!(task.entity.read_count, 1);
        assert!(!task.entity.read_time.is_empty());
    }
    
    #[test]
    fn test_change_status_to_cancelled() {
        let mut task = Task::new();
        let start = Utc::now();
        let end = start + Duration::minutes(30);
        
        task.change_status(TaskStatus::Cancelled, start, end);
        
        assert_eq!(task.status, TaskStatus::Cancelled);
        // 取消，阅读过，但是不值当，浪费时间的阅读
        assert_eq!(task.entity.read_count, 0);
        assert!(!task.entity.read_time.is_empty());
    }
    
    #[test]
    fn test_change_status_to_in_progress() {
        let mut task = Task::new();
        let start = Utc::now();
        let end = start + Duration::minutes(30);
        
        task.change_status(TaskStatus::InProgress, start, end);
        
        assert_eq!(task.status, TaskStatus::InProgress);
        // 进行中，不记录阅读（根据业务逻辑）
        assert_eq!(task.entity.read_count, 0);
    }
    
    #[test]
    fn test_change_status_to_postponed() {
        let mut task = Task::new();
        let start = Utc::now();
        let end = start + Duration::minutes(30);
        
        task.change_status(TaskStatus::Postponed, start, end);
        
        assert_eq!(task.status, TaskStatus::Postponed);
        assert_eq!(task.entity.read_count, 0);
    }
    
    #[test]
    fn test_change_status_to_not_started() {
        let mut task = Task::new();
        let start = Utc::now();
        let end = start + Duration::minutes(30);
        
        // 先改成其他状态
        task.change_status(TaskStatus::InProgress, start, end);
        assert_eq!(task.status, TaskStatus::InProgress);
        
        // 再改回 NotStarted
        task.change_status(TaskStatus::NotStarted, start, end);
        assert_eq!(task.status, TaskStatus::NotStarted);
    }
    
    #[test]
    fn test_change_status_multiple_times() {
        let mut task = Task::new();
        let start1 = Utc::now();
        let end1 = start1 + Duration::minutes(30);
        
        // 第一次阅读
        task.change_status(TaskStatus::Completed, start1, end1);
        assert_eq!(task.entity.read_count, 1);
        
        let start2 = Utc::now();
        let end2 = start2 + Duration::minutes(45);
        
        // 第二次阅读
        task.change_status(TaskStatus::Completed, start2, end2);
        assert_eq!(task.entity.read_count, 2);
    }
    
    #[test]
    fn test_change_status_with_zero_minutes() {
        let mut task = Task::new();
        let start = Utc::now();
        let end = start; // 0 分钟
        
        task.change_status(TaskStatus::Completed, start, end);
        
        assert_eq!(task.entity.read_count, 1);
    }
    #[test]
    fn test_task_new() {
        let task = Task::new();
        assert!(task.entity.description.is_none());
        assert_eq!(task.status, TaskStatus::NotStarted);
        assert_eq!(task.entity.read_count, 0);
        assert!(task.entity.read_time.is_empty());
    }

}
