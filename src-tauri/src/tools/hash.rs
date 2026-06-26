// src/utils/hash.rs
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use sha2::{Sha256, Digest};
use hex;

const BLOCK_SIZE: u64 = 8192;  // 8KB

/// 计算文件的三段式 SHA-256 哈希（前8KB + 中8KB + 后8KB）
/// 
/// # 参数
/// - `path`: 文件路径
/// 
/// # 返回
/// - `Ok(String)`: 64 位十六进制哈希字符串
/// 
/// # 算法
/// 1. 读取文件开头 8KB
/// 2. 读取文件中间 8KB
/// 3. 读取文件末尾 8KB
/// 4. 将三段数据拼接后计算 SHA-256
pub fn compute_hash(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let file_size = file.metadata()?.len();
    
    let mut hasher = Sha256::new();
    
    // 第一段：开头 8KB
    let head = read_block(&mut file, 0, BLOCK_SIZE)?;
    hasher.update(&head);
    
    // 第二段：中间 8KB
    let middle_start = if file_size > BLOCK_SIZE * 2 {
        (file_size - BLOCK_SIZE * 2) / 2
    } else {
        0
    };
    let middle = read_block(&mut file, middle_start, BLOCK_SIZE)?;
    hasher.update(&middle);
    
    // 第三段：末尾 8KB
    let tail_start = if file_size > BLOCK_SIZE {
        file_size - BLOCK_SIZE
    } else {
        0
    };
    let tail = read_block(&mut file, tail_start, BLOCK_SIZE)?;
    hasher.update(&tail);
    
    let hash = hasher.finalize();
    Ok(hex::encode(hash))
}

/// 读取指定位置的数据块
fn read_block(file: &mut File, start: u64, size: u64) -> Result<Vec<u8>, std::io::Error> {
    let mut buffer = vec![0; size as usize];
    
    file.seek(SeekFrom::Start(start))?;
    let bytes_read = file.read(&mut buffer)?;
    buffer.truncate(bytes_read);
    
    Ok(buffer)
}

/// 计算文件完整哈希（用于小文件或精确校验）
pub fn compute_full_hash(path: &str) -> Result<String, std::io::Error> {
    use std::io::BufReader;
    
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut hasher = Sha256::new();
    let mut buffer = [0; BLOCK_SIZE as usize];
    
    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
    }
    
    let hash = hasher.finalize();
    Ok(hex::encode(hash))
}

/// 计算字符串的 SHA-256（用于元数据）
pub fn compute_hash_from_str(data: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data.as_bytes());
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;
    
    #[test]
    fn test_small_file_less_than_8kb() {
        // 文件小于 8KB，只读开头
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"hello world").unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        let hash = compute_hash(path).unwrap();
        assert_eq!(hash.len(), 64);
    }
    
    #[test]
    fn test_file_exactly_8kb() {
        // 文件正好 8KB
        let mut temp_file = NamedTempFile::new().unwrap();
        let data = vec![b'A'; BLOCK_SIZE as usize];
        temp_file.write_all(&data).unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        let hash = compute_hash(path).unwrap();
        assert_eq!(hash.len(), 64);
    }
    
    #[test]
    fn test_large_file() {
        // 大文件：测试三段式读取
        let mut temp_file = NamedTempFile::new().unwrap();
        let data = vec![b'X'; 1024 * 1024]; // 1MB 文件
        temp_file.write_all(&data).unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        let hash = compute_hash(path).unwrap();
        let full_hash = compute_full_hash(path).unwrap();
        
        // 三段式哈希 ≠ 完整哈希（因为只读了部分数据）
        assert_ne!(hash, full_hash);
        assert_eq!(hash.len(), 64);
    }
    
    #[test]
    fn test_consistency() {
        // 相同文件的三段式哈希应该一致
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"This is a test file for hash consistency").unwrap();
        let path = temp_file.path().to_str().unwrap();
        
        let hash1 = compute_hash(path).unwrap();
        let hash2 = compute_hash(path).unwrap();
        
        assert_eq!(hash1, hash2);
    }
}
