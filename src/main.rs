use std::collections::HashMap;
use std::io::{self, Write};

// ファイルシステムの定義
struct VirtualFileSystem {
files: HashMap<String, String>,
current_dir: String,
}

impl VirtualFileSystem {
fn new() -> Self {
let mut files = HashMap::new();
// 初期ファイルを作成
files.insert(”/welcome.txt”.to_string(), “Welcome to MiniOS!\nThis is a simple CUI operating system written in Rust.”.to_string());
files.insert(”/readme.txt”.to_string(), “Available commands:\n- ls: list files\n- cat <file>: display file content\n- echo <text>: print text\n- mkdir <dir>: create directory\n- pwd: print working directory\n- help: show this help\n- exit: quit MiniOS”.to_string());

```
    VirtualFileSystem {
        files,
        current_dir: "/".to_string(),
    }
}

fn list_files(&self) -> Vec<String> {
    self.files.keys()
        .filter(|path| path.starts_with(&self.current_dir))
        .map(|s| s.clone())
        .collect()
}

fn read_file(&self, path: &str) -> Option<&String> {
    let full_path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("{}{}", self.current_dir, path)
    };
    self.files.get(&full_path)
}

fn write_file(&mut self, path: &str, content: String) {
    let full_path = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("{}{}", self.current_dir, path)
    };
    self.files.insert(full_path, content);
}
```

}

// シェルの定義
struct Shell {
fs: VirtualFileSystem,
running: bool,
}

impl Shell {
fn new() -> Self {
Shell {
fs: VirtualFileSystem::new(),
running: true,
}
}

```
fn run(&mut self) {
    println!("=================================");
    println!("   MiniOS v0.1.0");
    println!("   Type 'help' for commands");
    println!("=================================\n");

    while self.running {
        print!("miniOS:{}$ ", self.fs.current_dir);
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        
        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        self.execute_command(input);
    }

    println!("Shutting down MiniOS...");
}

fn execute_command(&mut self, input: &str) {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return;
    }

    let command = parts[0];
    let args = &parts[1..];

    match command {
        "ls" => self.cmd_ls(),
        "cat" => self.cmd_cat(args),
        "echo" => self.cmd_echo(args),
        "pwd" => self.cmd_pwd(),
        "write" => self.cmd_write(args),
        "help" => self.cmd_help(),
        "exit" | "quit" => self.running = false,
        "clear" => print!("\x1B[2J\x1B[1;1H"),
        _ => println!("Command not found: {}", command),
    }
}

fn cmd_ls(&self) {
    let files = self.fs.list_files();
    if files.is_empty() {
        println!("No files found");
    } else {
        for file in files {
            println!("{}", file);
        }
    }
}

fn cmd_cat(&self, args: &[&str]) {
    if args.is_empty() {
        println!("Usage: cat <filename>");
        return;
    }

    match self.fs.read_file(args[0]) {
        Some(content) => println!("{}", content),
        None => println!("File not found: {}", args[0]),
    }
}

fn cmd_echo(&self, args: &[&str]) {
    println!("{}", args.join(" "));
}

fn cmd_pwd(&self) {
    println!("{}", self.fs.current_dir);
}

fn cmd_write(&mut self, args: &[&str]) {
    if args.len() < 2 {
        println!("Usage: write <filename> <content>");
        return;
    }

    let filename = args[0];
    let content = args[1..].join(" ");
    self.fs.write_file(filename, content);
    println!("File written: {}", filename);
}

fn cmd_help(&self) {
    println!("Available commands:");
    println!("  ls           - List files");
    println!("  cat <file>   - Display file content");
    println!("  echo <text>  - Print text");
    println!("  write <file> <content> - Write to file");
    println!("  pwd          - Print working directory");
    println!("  clear        - Clear screen");
    println!("  help         - Show this help");
    println!("  exit         - Exit MiniOS");
}
```

}

// メインエントリーポイント
fn main() {
let mut shell = Shell::new();
shell.run();
}
