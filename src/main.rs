use clap::Parser;
use std::fs;
use std::path::Path;
use textwrap::fill;
use thiserror::Error;

/// 自定义错误类型
#[derive(Error, Debug)]
enum CowError {
    #[error("文件读取错误: {0}")]
    FileReadError(#[from] std::io::Error),
    
    #[error("无效的奶牛文件格式：必须包含至少两行")]
    InvalidCowFormat,
    
    #[error("奶牛文件路径无效")]
    InvalidPath,
}

/// Rust实现的cowsay命令行工具，支持自定义奶牛文件
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// 要让奶牛说的文本
    text: String,

    /// 选择内置奶牛样式（默认: default）
    #[arg(short, long, default_value = "default", conflicts_with = "cow_file")]
    cow: String,

    /// 从文件加载自定义奶牛样式
    #[arg(short = 'a', long, conflicts_with = "cow")]
    cow_file: Option<String>,
}

// 奶牛样式定义
struct CowStyle {
    face: String,
    body: String,
}

impl CowStyle {
    // 获取内置样式的奶牛
    fn get_builtin(style: &str) -> Self {
        match style.to_lowercase().as_str() {
            "default" => CowStyle {
                face: " \\ ^__^".to_string(),
                body: "  \\(oo)\\_______\n   (__)\\       )\\/\\\n       ||----w |\n       ||     ||".to_string(),
            },
            "borg" => CowStyle {
                face: " \\^==^\\".to_string(),
                body: "  (--)\\_______\n (__)\\       )\\/\\\n     ||----w |\n     ||     ||".to_string(),
            },
            "dead" => CowStyle {
                face: " \\xx__xx\\".to_string(),
                body: "  (xx)\\_______\n (__)\\       )\\/\\\n     ||----w |\n     ||     ||".to_string(),
            },
            _ => CowStyle {
                face: " \\^__^\\".to_string(),
                body: "  (oo)\\_______\n (__)\\       )\\/\\\n     ||----w |\n     ||     ||".to_string(),
            },
        }
    }

    // 从文件加载自定义奶牛
    fn from_file(path: &str) -> Result<Self, CowError> {
        let path = Path::new(path);
        if !path.is_file() {
            return Err(CowError::InvalidPath);
        }

        let content = fs::read_to_string(path)?;
        let mut lines: Vec<&str> = content.split('\n').collect();
        
        // 奶牛文件必须至少包含两行：第一行是脸，其余是身体
        if lines.len() < 2 {
            return Err(CowError::InvalidCowFormat);
        }

        let face = lines.remove(0).to_string();
        let body = lines.join("\n");

        Ok(CowStyle { face, body })
    }
}

// 打印气泡和文本
fn print_speech_bubble(text: &str) {
    let wrapped_text = fill(text, 40);
    let lines: Vec<&str> = wrapped_text.split('\n').collect();
    let line_count = lines.len();
    let max_line_length = lines.iter().map(|l| l.len()).max().unwrap_or(0);

    println!(" {}", "_".repeat(max_line_length + 2));
    for (i, line) in lines.iter().enumerate() {
        let padding = " ".repeat(max_line_length - line.len());
        match (line_count, i) {
            (1, _) => println!("< {} {} >", line, padding),
            (_, 0) => println!("/ {} {} \\", line, padding),
            (_, i) if i == line_count - 1 => println!("\\ {} {} /", line, padding),
            _ => println!("| {} {} |", line, padding),
        }
    }
    println!(" {}", "-".repeat(max_line_length + 2));
}

fn main() -> Result<(), CowError> {
    let args = Args::parse();

    // 打印对话气泡
    print_speech_bubble(&args.text);

    // 加载奶牛样式
    let cow = match args.cow_file {
        Some(path) => CowStyle::from_file(&path)?,
        None => CowStyle::get_builtin(&args.cow),
    };

    // 打印奶牛
    println!("{}", cow.face);
    println!("{}", cow.body);

    Ok(())
}