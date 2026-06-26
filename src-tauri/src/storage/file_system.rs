
use std::path::{Path, PathBuf};
use std::fs;
use std::io::{self, Write, ErrorKind}; // 补充了 Seek 和 SeekFrom

// 推荐按需导入，代码中使用 info!() 和 error!() 宏即可
use log::{info, error};

/// 这是一个纯粹的底层 I/O 工具，不关心任何业务数据
pub struct FileSystem {
    base_path: PathBuf,
}

impl FileSystem {
    pub fn new(base_path: impl AsRef<Path>) -> Self {
        Self {
            base_path: base_path.as_ref().to_path_buf(),
        }
    }
    ///根据偏差进行覆盖性写入
    pub fn change_offset(&mut self, filename:& str, offset: u32, data:&[u8])->io::Result<()>{
        // 1. 记录操作开始日志
        log::info!(
            "[FileSystem] 准备覆盖写入文件: {:?}, offset: {}, data_len: {}", 
            filename, offset, data.len()
        );
        if !self.base_path.exists(){
            let err_msg = format!("基础路径不存在: {:?}", self.base_path);
            log::error!("[FileSystem] {}", err_msg);
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                err_msg
            ));
        }

        let file_path = self.base_path.join(filename);
        if !file_path.exists(){
            let err_msg = format!("文件路径不存在：{:?}", file_path);
            log::error!("[FileSystem] {}", err_msg);
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                err_msg
            ));
        }

        let mut file = fs::OpenOptions::new()
            .write(true)
            .create(false)
            .open(&file_path)?;
        
        let file_len = file.metadata()?.len();
        if offset as u64 > file_len{
            let err_msg = format!(
                "偏移量 {} 超过了当前文件大小 {}，无法进行覆盖写入", 
                offset, file_len
            );
            log::error!("[FileSystem] {}", err_msg);
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                err_msg
            ));
        }
        use std::io::{Seek, SeekFrom};
        file.seek(SeekFrom::Start(offset as u64))?;
        file.write_all(data)?;
        
        // 7. 记录操作成功日志
        log::info!(
            "[FileSystem] 文件覆盖写入成功: {:?}, offset: {}, 写入长度: {}", 
            filename, offset, data.len()
        );
        Ok(())
    }
    ///追加内容：只接收文件名和字节数据
    pub fn append(&self, filename: &str, data: &[u8]) -> io::Result<()>{
        fs::create_dir_all(&self.base_path)?;
        let path = self.base_path.join(filename);

        let mut file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path)?;

        file.write_all(data)?;

        Ok(())


    }
    /// 通用的保存方法：只接收文件名和字节数据
    pub fn save(&self, filename: &str, data: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.base_path)?;
        let path = self.base_path.join(filename);
        fs::write(path, data)
    }

    /// 通用的读取方法：只接收文件名，返回字节数据
    pub fn load(&self, filename: &str) -> io::Result<Vec<u8>> {
        let path = self.base_path.join(filename);
        fs::read(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_change_offset_with_u32_little_endian() {
        let dir = tempdir().unwrap();
        let mut fs = FileSystem::new(dir.path());

        // 1. 准备一个 8 字节的初始二进制文件 (全为 0)
        let initial_data = [0u8; 8];
        fs.save("binary_data.bin", &initial_data).unwrap();

        // 2. 准备要写入的 u32 数据
        let my_u32: u32 = 0xDEADBEEF;
        // 转换为小端序字节数组 [0xEF, 0xBE, 0xAD, 0xDE]
        let u32_bytes = my_u32.to_le_bytes(); 

        // 3. 在 offset 2 的位置覆盖写入这 4 个字节
        fs.change_offset("binary_data.bin", 2, &u32_bytes).unwrap();

        // 4. 读取并验证
        let loaded_data = fs.load("binary_data.bin").unwrap();
        
        // 预期结果：
        // 前 2 字节是初始的 0
        assert_eq!(loaded_data[0..2], [0x00, 0x00]);
        // 中间 4 字节是小端序的 u32 数据
        assert_eq!(loaded_data[2..6], [0xEF, 0xBE, 0xAD, 0xDE]);
        // 最后 2 字节是初始的 0
        assert_eq!(loaded_data[6..8], [0x00, 0x00]);
    }

    #[test]
    fn test_change_offset_success() {
        let dir = tempdir().unwrap();
        let mut fs = FileSystem::new(dir.path());

        // 1. 先创建一个包含初始内容的文件
        fs.save("data.bin", b"Hello, World!").unwrap();

        // 2. 在 offset 7 的位置覆盖写入 "Rust" (替换掉 "World!")
        fs.change_offset("data.bin", 7, b"Rust").unwrap();

        // 3. 读取并验证最终内容
        let loaded_data = fs.load("data.bin").unwrap();
        assert_eq!(loaded_data, b"Hello, Rustd!");
    }

    #[test]
    fn test_change_offset_out_of_bounds() {
        let dir = tempdir().unwrap();
        let mut fs = FileSystem::new(dir.path());

        // 1. 创建一个短文件
        fs.save("short.txt", b"Hi").unwrap();

        // 2. 尝试在 offset 10 的位置写入（超过了文件大小 2）
        let result = fs.change_offset("short.txt", 10, b"Data");
        
        // 3. 验证应该返回 InvalidInput 错误
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn test_change_offset_file_not_found() {
        let dir = tempdir().unwrap();
        let mut fs = FileSystem::new(dir.path());

        // 尝试对一个不存在的文件进行覆盖写入
        let result = fs.change_offset("ghost.bin", 0, b"Data");
        
        // 验证应该返回 NotFound 错误
        assert!(result.is_err());
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
    }
    #[test]
    fn test_append_to_file() {
        let dir = tempdir().unwrap();
        let fs = FileSystem::new(dir.path());

        let filename = "log.txt";

        // 1. 第一次追加
        fs.append(filename, b"Line 1\n").unwrap();
        let data = fs.load(filename).unwrap();
        assert_eq!(data, b"Line 1\n");

        // 2. 第二次追加
        fs.append(filename, b"Line 2\n").unwrap();
        let data = fs.load(filename).unwrap();
        // 验证内容是否真的拼接在一起了
        assert_eq!(data, b"Line 1\nLine 2\n");
    }

    #[test]
    fn test_save_and_load_success() {
        // 1. 创建一个系统临时目录，测试结束后会自动清理
        let dir = tempdir().unwrap();
        let fs = FileSystem::new(dir.path());

        // 2. 测试保存
        let filename = "test_note.txt";
        let data = b"Hello, FalseNote!";
        fs.save(filename, data).unwrap();

        // 3. 测试读取并验证内容
        let loaded_data = fs.load(filename).unwrap();
        assert_eq!(loaded_data, data);
    }

    #[test]
    fn test_load_nonexistent_file() {
        let dir = tempdir().unwrap();
        let fs = FileSystem::new(dir.path());

        // 尝试读取一个不存在的文件，应该返回 Err
        let result = fs.load("ghost_file.txt");
        assert!(result.is_err());
        
        // 进一步验证错误类型是 NotFound
        assert_eq!(result.unwrap_err().kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn test_save_creates_subdirectories() {
        let dir = tempdir().unwrap();
        // 故意设置一个不存在的深层路径
        let fs = FileSystem::new(dir.path().join("deep/nested/path"));

        let data = b"Nested data";
        fs.save("note.txt", data).unwrap();

        let loaded_data = fs.load("note.txt").unwrap();
        assert_eq!(loaded_data, data);
    }

    #[test]
    fn test_overwrite_existing_file() {
        let dir = tempdir().unwrap();
        let fs = FileSystem::new(dir.path());

        fs.save("note.txt", b"old content").unwrap();
        fs.save("note.txt", b"new content").unwrap();

        let loaded_data = fs.load("note.txt").unwrap();
        assert_eq!(loaded_data, b"new content");
    }
}
