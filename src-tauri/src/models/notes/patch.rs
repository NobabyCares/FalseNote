use bytemuck::{Pod, Zeroable, bytes_of, from_bytes};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::io::{self, Write, Seek, SeekFrom};
use std::path::PathBuf;
use std::mem;

/// ✅ 核心修正：Content 的真实偏移 = 记录起点 + 固定头部大小(24B)
const HEADER_SIZE: u32 = (mem::size_of::<PatchMeta>() + mem::size_of::<i64>()) as u32;

/// 内存中的业务 Patch（灵活布局）
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Patch {
    pub note_id: u32,
    pub timestamp_secs: i64,
    /// 仅在写入磁盘后或从磁盘加载时才有值
    #[serde(skip)] 
    pub meta: Option<PatchMeta>,
    pub content: PatchContent,
}

/// 磁盘上的 Patch 元数据（严格固定 16 字节，纯物理寻址）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct PatchMeta {
    pub patch_id: u32,         // 对应 note_id 或独立自增 ID
    pub patch_offset: u32,     // 整个 Patch 记录在文件中的起始偏移
    pub patch_len: u32,        // Content 序列化后的精确字节长度
    pub _padding: [u8; 4],     
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum PatchContent {
    SnapshotRef { path: String},
    InlinePatch { diff: Vec<EditOp> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditOp {
    Equal(String),
    Delete(String),
    Insert(String),
}

impl EditOp {
    pub fn insert_from_bytes(bytes: &[u8]) -> Self {
        Self::Insert(String::from_utf8_lossy(bytes).into_owned())
    }
}

impl Patch {
    /// 1. 纯业务构造：此时 meta 为 None
    pub fn new(note_id: u32, content: PatchContent) -> Self {
        Self {
            note_id,
            timestamp_secs: Utc::now().timestamp(),
            meta: None,
            content,
        }
    }


    pub fn write_to<W: Write + Seek>(&mut self, writer: &mut W) -> io::Result<()> {
        // 阶段 A: 预计算变长体大小
        let content_bytes = serde_json::to_vec(&self.content)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        
        // 阶段 B: 获取当前写入位置（这是整条记录的起点）
        let record_start = writer.stream_position()? as u32;
        
        let content_offset = record_start + HEADER_SIZE;
        
        // 阶段 C: 构建并写入固定头部
        let meta = PatchMeta {
            patch_id: self.note_id,
            patch_offset: content_offset, // ✅ 现在精确指向 Content 的第一个字节
            patch_len: content_bytes.len() as u32,
            _padding: [0u8; 4],
        };
        
        writer.write_all(bytes_of(&meta))?;
        writer.write_all(&self.timestamp_secs.to_le_bytes())?;
        
        // 阶段 D: 写入变长体
        writer.write_all(&content_bytes)?;
        
        // 阶段 E: 回填物理寻址信息到内存对象
        self.meta = Some(meta);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;


#[test]
fn test_snapshot_ref_serialization_layout() {
    use std::io::{Cursor, Write};

    // 1. 构造测试数据
    let content = PatchContent::SnapshotRef {
        path: String::from("/snap/2026-06-20.bin"),
    };

    // 2. 使用 Cursor 作为内存中的虚拟写入目标
    let mut cursor = Cursor::new(Vec::new());
    serde_json::to_writer(&mut cursor, &content).expect("SnapshotRef serialization failed");

    // 3. 提取原始字节进行布局断言
    let bytes = cursor.into_inner();
    let json_str = std::str::from_utf8(&bytes).expect("serialized output must be valid UTF-8");

    // 4. 验证 serde(tag="type", content="data") 产生的精确结构
    //    确保不是 untagged、adjacently tagged 或其他变体格式
    let parsed: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(parsed["type"], "SnapshotRef", "tag 字段必须精确匹配变体名");
    assert!(parsed["data"].is_object(), "content 必须是对象而非裸值");
    assert_eq!(
        parsed["data"]["path"], "/snap/2026-06-20.bin",
        "path 字段值必须完整保留，无截断/转义异常"
    );

    // 5. 验证反序列化往返一致性（布局正确 ≠ 语义正确）
    let deserialized: PatchContent = serde_json::from_slice(&bytes)
        .expect("round-trip deserialization must succeed");
    assert_eq!(deserialized, content, "序列化→反序列化必须产生完全相等的值");

    // 6. (可选) 验证字节级前缀，防止未来 serde 属性被意外修改
    //    tag="type" 策略下，JSON 必须以 {"type": 开头
    assert!(
        json_str.starts_with(r#"{"type":"SnapshotRef""#),
        "序列化输出必须以确定的 tag 前缀开头，当前输出: {}",
        json_str
    );
}

    #[test]
    fn test_content_offset_and_len_precision() {
        // 1. 构造包含变长数据的业务对象
        let original_content = PatchContent::InlinePatch {
            diff: vec![
                EditOp::Equal("context".into()),
                EditOp::Insert("新增内容".into()),
            ],
        };
        let mut patch = Patch::new(42, original_content.clone());

        // 2. 执行写入
        let mut buffer = Cursor::new(Vec::new());
        patch.write_to(&mut buffer).unwrap();

        // 3. 获取写入后回填的 Meta
        let meta = patch.meta.expect("写入后 meta 必须被回填");

        // 4. 【核心断言】验证物理寻址的绝对正确性
        let raw_bytes = buffer.into_inner();
        
        // 4.1 验证 patch_offset 确实跳过了固定头部 (24B)
        assert_eq!(
            meta.patch_offset, HEADER_SIZE,
            "patch_offset 必须精确等于固定头部大小"
        );

        // 4.2 验证 patch_len 与预序列化的字节长度完全一致
        let expected_content_bytes = serde_json::to_vec(&original_content).unwrap();
        assert_eq!(
            meta.patch_len as usize, expected_content_bytes.len(),
            "patch_len 必须等于 Content 序列化后的真实字节数"
        );

        // 4.3 【终极验证】仅依靠 offset + len 从裸字节中还原业务数据
        let content_slice = &raw_bytes[meta.patch_offset as usize..]
            [..meta.patch_len as usize];
        
        let restored_content: PatchContent = serde_json::from_slice(content_slice)
            .expect("使用 patch_offset/len 切出的字节必须能成功反序列化");

        assert_eq!(restored_content, original_content);
    }

    #[test]
    fn test_meta_pod_layout_safety() {
        // 验证 PatchMeta 的内存布局符合 bytemuck 零拷贝要求
        assert_eq!(std::mem::size_of::<PatchMeta>(), 16);
        assert_eq!(std::mem::align_of::<PatchMeta>(), 4);
        
        // 验证全零初始化是合法的 Pod 状态
        let zeroed = PatchMeta::zeroed();
        assert_eq!(zeroed.patch_id, 0);
        assert_eq!(zeroed.patch_offset, 0);
        assert_eq!(zeroed.patch_len, 0);
    }
}
