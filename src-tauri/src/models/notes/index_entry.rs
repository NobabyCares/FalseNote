
use std::mem;
use std::io::{self,Write,Read,Result};

use bytemuck::{Pod, Zeroable};
/// 【关键】确保结构体在内存和磁盘上的布局与 C 语言完全一致，
/// 消除 Rust 编译器可能做的字段重排优化。
#[derive(Debug,Copy,Clone,Pod,Zeroable)]
#[repr(C)]
pub struct IndexEntry {
    /// 对应 Patch 在数据文件中的绝对物理偏移量 (Byte)
    /// Append-Only 模型下此值一旦写入永不改变
    pub patch_offset: u32,

    /// 对应 Patch 携带的 Content 长度 (Byte)
    /// 读取时用于精确分配 buffer 或跳过数据，无需解析数据文件头
    pub content_length: u32,

}
impl IndexEntry{
    pub fn new(patch_offset:u32, content_length: u32)->Self{
        Self{
            patch_offset,
            content_length
        }
    } 

/// 写入文件：利用 bytemuck 直接写入整个结构体（零拷贝）
    pub fn write_to<W: Write>(&self, writer: &mut W) -> io::Result<()> {
// 🛡️ 【编译器防御】：如果在极其罕见的大端机器上编译此代码，直接报错中断编译
        #[cfg(target_endian = "big")]
        compile_error!("❌ False Note Engine 目前仅支持小端序(Little-Endian)架构！");

        // 直接将结构体转为字节切片并写入，无需逐字段处理

        writer.write_all(bytemuck::bytes_of(self))?;

        Ok(())

    }

/// 从流中读取：直接读取 32 字节并转换为结构体
    pub fn read_from<R: Read>(reader: &mut R) -> io::Result<Self> {
// 🛡️ 【编译器防御】：如果在极其罕见的大端机器上编译此代码，直接报错中断编译
        #[cfg(target_endian = "big")]
        compile_error!("❌ False Note Engine 目前仅支持小端序(Little-Endian)架构！");
        let mut index_entry = IndexEntry::new(0,0);
        // 读取精确的 32 字节到结构体的内存中
        reader.read_exact(bytemuck::bytes_of_mut(&mut index_entry))?;
       
        Ok(index_entry)
    }
 
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 【生命线测试】确保索引条目严格为 8 字节且无 Padding
    /// 这是 O(1) 公式 `base + N * 8` 成立的绝对前提！
    #[test]
    fn test_index_entry_layout() {
        assert_eq!(std::mem::size_of::<IndexEntry>(), 8);
        assert_eq!(std::mem::align_of::<IndexEntry>(), 4);
    }
}
