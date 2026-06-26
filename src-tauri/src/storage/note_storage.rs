
use super::FileSystem;
// 1. 结构体定义
pub struct NoteStorage {
    file_system: FileSystem
}

impl NoteStorage{
    pub fn new(path: String)->Self{
        Self{
            file_system: FileSystem::new(path)
        }
    }
}

#[cfg(test)]
mod tests{

}

