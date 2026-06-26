// src/models/node_core.rs
use crate::tools::compute_hash;
use chrono::{DateTime, Utc};
use hex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeCore {
    pub id: u32,
    pub name: String,
    pub path: String,
    pub hash: Option<String>,
    pub hidden: bool,
    pub node_type: Option<String>,

}

impl NodeCore {
    /// 创建新节点（id=0 表示未保存）
    pub fn new(name: String, path: String) -> Self {
        let node_type = match Path::new(&path).extension(){
            Some(e) => {
                Some(e.to_string_lossy().to_lowercase())
            }
            None => {
                Some("folder".to_string())
            }
        };

        Self {
            id: 0,
            name,
            path,
            hash: None,
            hidden: false,
            node_type: node_type,
        }
    }

    /// 计算节点内容的 SHA-256 哈希
    pub fn set_hash(&mut self) {
        if self.hash.is_none() {
            self.hash = Some(compute_hash(&self.path).expect("REASON"));
        }
    }
    /// 更新哈希值（内部调用）
    pub fn update_hash(&mut self) {
        self.hash = Some(compute_hash(&self.path).expect("REASON"));
    }

    /// 验证当前哈希是否匹配内容
    pub fn verify_hash(&self) -> bool {
        todo!();
    }

    /// 修改名称
    pub fn change_name(&mut self, name: String) {
        self.name = name;
    }

    /// 修改路径
    pub fn change_path(&mut self, path: String) {
        self.node_type = Path::new(&path).extension().map(|e| e.to_string_lossy().to_lowercase());
        self.path = path;

    }

    /// 判断是否已保存到数据库
    pub fn is_saved(&self) -> bool {
        self.id != 0
    }
    //改变是否隐藏数据
    pub fn change_hidden(&mut self, hidde_status: bool) {
        self.hidden = hidde_status;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    #[test]
    fn test_new() {
        let mut node = NodeCore::new("测试".to_string(), "/path".to_string());
        assert_eq!(node.id, 0);
        assert_eq!(node.name, "测试");
        assert_eq!(node.path, "/path");

        assert!(node.hash.is_none());
        assert!(node.node_type.is_some());
        assert_eq!(node.node_type.as_ref().unwrap(),"folder");
        node.change_path("xx/xxx.Pdf".to_string());
        assert!(node.node_type.is_some());
        assert_eq!(node.node_type.as_ref().unwrap(), "pdf");
        assert!(!node.is_saved());
    }
    #[test]
    fn test_set_hash() {
        // 创建临时文件
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"test content").unwrap();
        let path = temp_file.path().to_str().unwrap();

        // 创建节点，初始 hash 为 None
        let mut node = NodeCore::new("test".to_string(), path.to_string());
        assert!(node.hash.is_none());

        // 第一次调用 set_hash，应该计算 hash
        node.set_hash();
        assert!(node.hash.is_some());
        let first_hash = node.hash.clone();

        // 第二次调用 set_hash，应该不再计算，hash 保持不变
        node.set_hash();
        let second_hash = node.hash.clone();
        assert_eq!(first_hash, second_hash);
    }
}
