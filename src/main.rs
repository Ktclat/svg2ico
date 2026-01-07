use std::env;
use std::fs::File;
use std::io::{self, BufWriter, Write}; // 引入 Write trait 以便刷新 stdout
use std::path::{Path, PathBuf};

use resvg::tiny_skia::{Pixmap, Transform};
use resvg::usvg::{Options, Tree, FitTo};
use ico::{IconDir, IconDirEntry, IconImage, ResourceType};

fn main() {
    // 1. 获取命令行参数
    let args: Vec<String> = env::args().collect();

    // 2. 如果用户直接双击打开（没有参数），提示用法
    if args.len() < 2 {
        println!("❌ 未检测到输入文件。");
        println!("💡 使用方法：请将 .svg 文件【拖拽】到此 exe 图标上。");
        pause_exit();
        return;
    }

    // 3. 获取输入文件路径
    let input_path_str = &args[1];
    let input_path = Path::new(input_path_str);
    
    // 4. 自动生成输出路径 (同目录下，后缀改为 .ico)
    let output_path = input_path.with_extension("ico");

    println!("🚀 正在处理: {}", input_path.display());

    // 执行转换逻辑
    match convert_svg_to_ico(input_path, &output_path) {
        Ok(_) => {
            println!("✅ 转换成功！");
            println!("📁 输出文件: {}", output_path.display());
        }
        Err(e) => {
            println!("💥 发生错误: {}", e);
        }
    }

    // 5. 暂停，等待用户按回车（防止窗口秒关）
    pause_exit();
}

/// 核心转换逻辑封装
fn convert_svg_to_ico(input: &Path, output: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let svg_data = std::fs::read(input)
        .map_err(|e| format!("无法读取 SVG 文件: {}", e))?;

    let opt = Options::default();
    let tree = Tree::from_data(&svg_data, &opt)?;

    let sizes = [16, 24, 32, 48, 64, 128, 256];
    let mut icon_dir = IconDir::new(ResourceType::Icon);

    for &size in &sizes {
        let mut pixmap = Pixmap::new(size, size)
            .ok_or("内存分配失败")?;
        
        resvg::render(
            &tree,
            FitTo::Size(size, size),
            Transform::identity(),
            pixmap.as_mut(),
        ).ok_or("渲染 SVG 失败")?;

        // 去预乘，修复黑边
        let straight_rgba = demultiply_alpha(pixmap.data());

        let icon_image = IconImage::from_rgba_data(size, size, straight_rgba);
        let entry = IconDirEntry::encode(&icon_image)?;
        icon_dir.add_entry(entry);
    }

    let file = File::create(output)?;
    let mut writer = BufWriter::new(file);
    icon_dir.write(&mut writer)?;

    Ok(())
}

/// 去预乘 Alpha (修复透明边缘黑边问题)
fn demultiply_alpha(data: &[u8]) -> Vec<u8> {
    let mut new_data = Vec::with_capacity(data.len());
    for chunk in data.chunks(4) {
        let r = chunk[0] as u32;
        let g = chunk[1] as u32;
        let b = chunk[2] as u32;
        let a = chunk[3] as u32;

        if a > 0 {
            let r_new = (r * 255 / a) as u8;
            let g_new = (g * 255 / a) as u8;
            let b_new = (b * 255 / a) as u8;
            new_data.extend_from_slice(&[r_new, g_new, b_new, a as u8]);
        } else {
            new_data.extend_from_slice(&[0, 0, 0, 0]);
        }
    }
    new_data
}

/// 暂停函数：等待用户按回车
fn pause_exit() {
    print!("\n按回车键退出...");
    io::stdout().flush().unwrap(); // 确保文字立即显示
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
}