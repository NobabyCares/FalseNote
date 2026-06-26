// 
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


use log::info;
use std::fs;
use std::path::Path;
use tauri::Manager;
use fast_log::config::Config; // 引入 Config 构建器

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // 2. 在 Tauri 启动时，获取系统标准的日志目录
            // 如果获取失败，这里会直接 panic 并给出明确提示
            let log_dir = app.path().app_log_dir().expect("无法获取应用日志目录");
            println!("🚨 [Tauri] 日志目录真实路径: {:?}", log_dir); // 👈 加上这行
            // 3. 确保日志文件夹存在
            if !log_dir.exists() {
                fs::create_dir_all(&log_dir).expect("无法创建日志目录！");
            }

            // 4. 拼接完整的日志文件路径
            let log_file_path = log_dir.join("app.log");

            // 5. 初始化 fast_log
            fast_log::init(
                Config::new()
                    .console() // 同时输出到控制台
                    .file(log_file_path.to_str().unwrap()) // 输出到系统标准日志目录
                    .chan_len(Some(1000)) 
            ).expect("日志系统初始化失败！");

            info!("笔记应用启动成功！日志已保存至: {:?}", log_file_path);
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

   false_note_lib::run()
}


