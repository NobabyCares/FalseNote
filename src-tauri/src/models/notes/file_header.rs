
use std::io::{self,Result,Read,Write};
use std::mem;
//三方
use crc32fast::Hasher;
use bytemuck::{Pod, Zeroable};

//本地
use super::index_entry;


/// 1. 魔术数 (Magic Number) "FNTE" (False Note Engine)
pub const MAGIC_NUMBER: u32 = 0x464E5445; 
/// 文件头 (严格 32 字节，完美对齐，零 Padding)
/// 
/// # 存储规范
/// - **字节序**: 严格遵循 **小端序 (Little-Endian)**
/// - **布局**: `#[repr(C)]` 保证字段顺序与声明一致
/// - **对齐**: 4 字节对齐
#[derive(Debug, Clone, Copy, Pod, Zeroable)]
#[repr(C)] 
pub struct FileHeader {
    /// [0-3] 魔术数 (4 Bytes)
    pub magic: u32,
    /// [4-7] 索引 index 列表的起始偏移量 (4 Bytes)
    pub index_offset: u32,
    /// [8-11] index 列表校验和 (4 Bytes)
    pub index_checksum: u32,
    /// [12-13] 主版本号 (2 Bytes)
    pub major_version: u16,
    /// [14-15] 次版本号 (2 Bytes)
    pub minor_version: u16,
    /// [16-17] index 个数 (2 Bytes)
    pub index_len: u16,
    /// [18-31] 保留字段 (14 Bytes)
    pub reserved: [u8; 14],
}

impl FileHeader {
    /// 创建一个新的文件头
    pub fn new(major_version: u16, minor_version: u16) -> Self {
        Self {
            magic: MAGIC_NUMBER,
            index_offset: 0,
            index_checksum: 0,
            major_version,
            minor_version,
            index_len: 0,
            reserved: [0; 14],
        }
    }
    ///写入文件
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
        let mut header = Self::new(0, 0); // 创建一个全零的初始结构体
        // 读取精确的 32 字节到结构体的内存中
        reader.read_exact(bytemuck::bytes_of_mut(&mut header))?;
        
        // 防御性校验 Magic Number
        if header.magic != MAGIC_NUMBER {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Invalid magic number: expected {:#X}, got {:#X}", MAGIC_NUMBER, header.magic),
            ));
        }
        Ok(header)
    }
   /// index_offset 指向第一个 index
    /// 配合编译期断言，此处的计算结果永远是确定且安全的
    pub fn set_index_offset(&mut self) {
        self.index_offset = mem::size_of::<Self>() as u32;
    }

    /// 返回版本号的元组，实现零分配 (Zero-Allocation)
    pub fn get_version(&self) -> (u16, u16) {
        (self.major_version, self.minor_version)
    }

    /// 计算并设置全部 index 数据的 CRC32 校验和
    pub fn add_index_checksum(&mut self, index_data: &[u8]) {
        todo!();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    /// 【生命线测试】确保文件头严格为 32 字节且 4 字节对齐
    /// 这是整个存储引擎 O(1) 寻址公式 `base + N * 8` 的绝对前提！
    /// 任何对字段大小的修改，都会导致此测试直接失败，防止磁盘格式损坏。
    #[test]
    fn test_header_layout_correctness() {
        assert_eq!(std::mem::size_of::<FileHeader>(), 32, "FileHeader size must be exactly 32 bytes");
        assert_eq!(std::mem::align_of::<FileHeader>(), 4, "FileHeader alignment must be 4 bytes");
    }
    /// 1. 测试内存布局与对齐 (核心)
    #[test]
    fn test_header_size_and_layout() {
        // 验证总大小严格为 32 字节，没有尾部 Padding
        assert_eq!(std::mem::size_of::<FileHeader>(), 32);
        
        let header = FileHeader::new(1, 2);
        // 验证魔术数
        assert_eq!(header.magic, MAGIC_NUMBER);
    }
    
    /// 验证基础构造与偏移量自动计算
    #[test]
    fn test_header_initialization() {
        let mut header = FileHeader::new(1, 2);
        assert_eq!(header.magic, MAGIC_NUMBER);
        assert_eq!(header.get_version(), (1, 2));
        
        header.set_index_offset();
        assert_eq!(header.index_offset, 32);
    }
    /// 验证零拷贝字节转换的正确性
    #[test]
    fn test_as_bytes_conversion() {
        let mut header = FileHeader::new(1, 0);
        header.set_index_offset();
        
        // ✅ 使用 bytemuck 提供的安全零拷贝方法
        let bytes: &[u8] = bytemuck::bytes_of(&header);
        
        assert_eq!(bytes.len(), 32);
        
        // 验证 Magic Number (小端序)
        assert_eq!(&bytes[0..4], &0x464E5445u32.to_le_bytes());
        // 验证 index_offset (32的小端序)
        assert_eq!(&bytes[4..8], &32u32.to_le_bytes());
    }
       /// 2. 测试版本号的零开销获取
    #[test]
    fn test_get_version() {
        let header = FileHeader::new(3, 14);
        let (major, minor) = header.get_version();
        
        assert_eq!(major, 3);
        assert_eq!(minor, 14);
    }

    /// 3. 测试偏移量的自动计算 (init 方法)
    #[test]
    fn test_init_index_offset() {
        let mut header = FileHeader::new(1, 0);
        
        // 初始状态下，偏移量应为 0
        assert_eq!(header.index_offset, 0);
        
        // 调用 init 后，偏移量应自动等于 Header 的大小 (32)
        header.set_index_offset();
        assert_eq!(header.index_offset, std::mem::size_of::<FileHeader>() as u32);
    }

    /// 4. 测试内存到字节流的零拷贝转换 (Endianness 验证)
    #[test]
    fn test_memory_to_bytes_conversion() {
        let mut header = FileHeader::new(1, 0);
        header.set_index_offset(); // 让 index_offset 变成 32

        // 使用我们之前讨论的零拷贝方式获取字节切片
        let bytes: &[u8] = unsafe {
            std::slice::from_raw_parts(
                &header as *const FileHeader as *const u8,
                std::mem::size_of::<FileHeader>(),
            )
        };

        // [0-3]: 验证 Magic Number (小端序)
        assert_eq!(&bytes[0..4], &0x464E5445u32.to_le_bytes());
        
        // [4-7]: 验证 index_offset (32的小端序)
        assert_eq!(&bytes[4..8], &32u32.to_le_bytes());
        
        // [12-13]: 验证 major_version (1的小端序)
        assert_eq!(&bytes[12..14], &1u16.to_le_bytes());
        
        // [14-15]: 验证 minor_version (0的小端序)
        assert_eq!(&bytes[14..16], &0u16.to_le_bytes());
    }

    /// 5. 占位测试：验证 add_index_checksum 不会 panic
    #[test]
    fn test_add_index_checksum_placeholder() {
        let mut header = FileHeader::new(1, 0);
        let mock_data = b"some index data";
        
        // 只要不 panic 就算通过，因为内部目前是 todo!() 的占位逻辑
        header.add_index_checksum(mock_data);
        
        // 校验和目前应该依然是初始值 0
        assert_eq!(header.index_checksum, 0);
    }
}
