
#[cfg(test)] // 告诉编译器：这个模块只在运行测试（cargo test）时才编译，正式打包时会被忽略
mod tests {
    // 引入测试需要的各种依赖
    use crate::models::notes::file_header::FileHeader;
    use crate::models::notes::index_entry::IndexEntry;
    use std::convert::TryInto; // 确保引入此 trait
    use std::mem::offset_of;
    use std::io::{Read, Seek, SeekFrom, Write};
    use tempfile::NamedTempFile; // 引入临时文件工具（测试结束后会自动清理垃圾）

    // 定义一个测试用的魔数（Magic Number），用于验证文件头是否正确
    pub const MAGIC_NUMBER: u32 = 0x464E5445; 

/// 【前置条件】初始化一个包含默认 FileHeader 的临时文件
/// 返回一个文件指针已经重置到开头（位置 0）的临时文件，供测试直接读取
fn file_header_setup() -> NamedTempFile {
    // 1. 创建默认的 FileHeader
    let mut header = FileHeader::new(1, 0);
    header.set_index_offset(); // 自动计算偏移量

    // 2. 创建临时文件（测试结束后会自动删除）
    let mut tmp_file = NamedTempFile::new().expect("Failed to create temp file");

    // 3. 写入 Header 并强制刷入磁盘
    header.write_to(&mut tmp_file).expect("Failed to write header");
    tmp_file.flush().expect("Failed to flush");

    // 4. 【关键】将文件指针重置到开头
    // 这样测试代码拿到 tmp_file 后，可以直接调用 read_from，无需再次 seek
    tmp_file.seek(SeekFrom::Start(0)).expect("Failed to seek to start");

    tmp_file
}
#[test]
fn test_header_layout_documentation() {
    // 明确记录每个字段的偏移量，一旦布局改变，此测试会立刻报错
    assert_eq!(offset_of!(FileHeader, magic), 0);
    assert_eq!(offset_of!(FileHeader, index_offset), 4);
    assert_eq!(offset_of!(FileHeader, index_checksum), 8);
    assert_eq!(offset_of!(FileHeader, major_version), 12);
    assert_eq!(offset_of!(FileHeader, minor_version), 14);
    assert_eq!(offset_of!(FileHeader, index_len), 16);
    assert_eq!(offset_of!(FileHeader, reserved), 18); // 18 是完全正确的！
}

    /// 【局部覆盖测试】验证 Seek + Write 的 In-place Update 行为
    #[test]
    fn test_partial_overwrite_with_seek() {
        // 1. 获取准备好的临时文件（此时文件头为 major=1, minor=0）
        let mut tmp_file = file_header_setup();

        // 2. 【定位】将文件指针移动到 `minor_version` 的位置
        // 在你的 FileHeader 中，minor_version 位于第 14-15 字节
        let minor_version_offset = offset_of!(FileHeader,minor_version); 
        tmp_file.seek(SeekFrom::Start(minor_version_offset.try_into().unwrap())).expect("Failed to seek to minor_version");

        // 3. 【局部写入】利用 bytemuck 优雅地将 u16 转为字节切片并覆盖写入
        let new_minor_version: u16 = 99;
        tmp_file.write_all(bytemuck::bytes_of(&new_minor_version)).expect("Failed to overwrite minor version");
        let new_index_len:u32 = 3;
        let index_len_offset = offset_of!(FileHeader, index_len); 
        tmp_file.seek(SeekFrom::Start(index_len_offset.try_into().unwrap())).expect("Failed to seek to minor_version");

        tmp_file.write_all(bytemuck::bytes_of(&new_index_len)).expect("Failed to overwrite index_len ");
        tmp_file.flush().expect("Failed to flush after overwrite");

        // 4. 【重置指针】回到文件开头，准备重新读取整个 Header
        tmp_file.seek(SeekFrom::Start(0)).expect("Failed to seek to start");

        // 5. 【读取并验证】
        let updated_header = FileHeader::read_from(&mut tmp_file).expect("Failed to read updated header");

        // 验证未被覆盖的字段是否完好无损
        assert_eq!(updated_header.magic, MAGIC_NUMBER, "Magic number should remain unchanged");
        assert_eq!(updated_header.major_version, 1, "Major version should remain unchanged");
        
        // 验证被局部覆盖的字段是否更新成功
        assert_eq!(updated_header.minor_version, 99, "Minor version should be updated to 99");
        
        //验证index_len 是否更新成功
        assert_eq!(updated_header.index_len,3 );
        
        // 验证文件大小和偏移量契约依然成立
        assert_eq!(std::mem::size_of::<FileHeader>(), 32, "FileHeader must be strictly 32 bytes");
        assert_eq!(updated_header.index_offset as usize, std::mem::size_of::<FileHeader>());
    }
    #[test] // 标记这是一个测试用例
    fn test_file_file_header_and_data_roundtrip() {
        // 1. 【构造数据】初始化一个文件头，主版本为0，次版本为1
        let mut file_header = FileHeader::new(0, 1);
        // 初始化第一个 IndexEntry 的偏移量（通常设置为紧跟在 FileHeader 后面的位置）
        file_header.set_index_offset();

        // 2. 【创建临时文件】在系统临时目录下创建一个真实的物理文件
        // 这个文件在 tmp_file 变量被销毁（测试结束）时会自动删除，不留垃圾
        let mut tmp_file = NamedTempFile::new().expect("Failed to create temp file");

        // 3. 【写入阶段】把 file_header 写入到临时文件中
        file_header.write_to(&mut tmp_file).expect("Failed to write file_header");
        // 强制将内存缓冲区的数据刷入物理磁盘，确保数据真正落盘
        tmp_file.flush().expect("Failed to flush buffer to disk");

        // 4. 【关键操作：重置文件指针】
        // 因为上一步写入后，文件内部的“读写磁头”已经移动到了 FileHeader 的末尾。
        // 如果不重置，下一步读取就会读到错误的位置。
        // SeekFrom::Start(0) 的意思就是：从文件绝对开头（偏移量 0）开始定位。
        tmp_file.seek(SeekFrom::Start(0)).expect("Failed to seek to start");

        // 5. 【读取阶段】从文件的当前位置（也就是刚才重置的开头）读取数据，还原成 FileHeader 结构体
        let read_file_header = FileHeader::read_from(&mut tmp_file).expect("Failed to read file_header");

        // 6. 【验证阶段】使用 assert_eq! 宏来断言读回的数据是否和写入时一模一样
        // 验证魔数是否正确（防止读错文件类型）
        assert_eq!(read_file_header.magic, MAGIC_NUMBER);
        // 验证主版本号是否为 0
        assert_eq!(read_file_header.major_version, 0, "Version mismatch");
        // 验证次版本号是否为 1
        assert_eq!(read_file_header.minor_version, 1, "Index count mismatch");
        
        // 验证 FileHeader 在内存中的对齐是否严格等于 4 字节
        assert_eq!(std::mem::align_of::<FileHeader>(), 4);
        
        // 验证 index_offset 的值是否刚好等于 FileHeader 的大小
        // （这保证了索引区紧紧挨着文件头，中间没有空隙）
        assert_eq!(file_header.index_offset as usize, std::mem::size_of::<FileHeader>());
    }
}
