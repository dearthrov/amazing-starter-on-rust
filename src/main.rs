use std::io::{self, Write};
use std::process::Command;
use std::fs;

pub const SERVER_IPS: &[(&str, &str)] = &[
    ("RED", "80.66.82.192"),
    ("YELLOW", "80.66.82.193"),
    ("GREEN", "80.66.82.194"),
    ("AZURE", "80.66.82.195"),
    ("SILVER", "80.66.82.196"),
    ("ROSE", "80.66.71.6"),
    ("BLACK", "80.66.82.40"),
    ("SKY", "80.66.82.41"),
];

const COMMAND_TEMPLATE: &str = r#""aggstarter.exe" -amazing -c -h {ip} -p 7777 -n {nick} --launcher --stream
"quick_asi.exe" -p gta_sa.exe -silent"#;

fn get_server_command(index: usize, nick: &str) -> Option<(&str, String)> {
    SERVER_IPS.get(index).map(|(name, ip)| {
        let command = COMMAND_TEMPLATE
            .replace("{ip}", ip)
            .replace("{nick}", nick);
        (*name, command)
    })
}

fn show_servers() {
    println!("\nСписок серверов:");
    println!("{}", "=".repeat(30));
    for (i, (name, ip)) in SERVER_IPS.iter().enumerate() {
        println!("{}. {} - {}", i + 1, name, ip);
    }
    println!("{}", "=".repeat(30));
}

fn execute_command(command: &str, args: &[&str], is_background: bool) -> Result<(), std::io::Error> {
    if is_background {
        Command::new(command)
            .args(args)
            .spawn()?;
    } else {
        let mut child = Command::new(command)
            .args(args)
            .spawn()?;
        child.wait()?;
    }
    Ok(())
}

fn execute_commands(server_index: usize, nick: &str) {
    if let Some((server_name, commands)) = get_server_command(server_index, nick) {
        println!("\nЗапускаю...: {} - {}", server_name, SERVER_IPS[server_index].1);

        for line in commands.lines().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            let parts: Vec<&str> = line.split_whitespace().map(|s| s.trim_matches('"')).collect();
            if parts.is_empty() { continue; }

            let command = parts[0];
            let args = &parts[1..];
            let is_background = command.contains("quick_asi.exe");

            if let Err(e) = execute_command(command, args, is_background) {
                eprintln!("Ошибка запуска: {}", e);
            }

            if !is_background {
                std::thread::sleep(std::time::Duration::from_millis(1000));
            }
        }
    }
}

fn is_valid_nickname(nick: &str) -> bool {
    !nick.is_empty() && nick.chars().all(|c| c.is_alphanumeric() || c == '_')
}

fn get_nickname() -> String {
    if let Ok(content) = fs::read_to_string("nickname.txt") {
        let trimmed = content.trim();
        if is_valid_nickname(trimmed) {
            return trimmed.to_string();
        }
    }
    "@dearthrov".to_string()
}

fn save_nickname(nick: &str) -> Result<(), std::io::Error> {
    fs::write("nickname.txt", nick)
}

fn clear_screen() {
    if cfg!(target_os = "windows") {
        let _ = Command::new("cmd").args(["/c", "cls"]).status();
    } else {
        let _ = Command::new("clear").status();
    }
}

fn get_server_choice_and_maybe_change_nick(nick: &mut String) -> bool {
    loop {
        show_servers();
        println!("Выберите сервер (1-{}), 'c' для смены ника, или 'q' для выхода:", SERVER_IPS.len());

        print!("> ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim().to_lowercase();

        match input.as_str() {
            "q" => return false,
            "c" => {
                clear_screen();
                println!("Введите новый ник:");
                print!("> ");
                io::stdout().flush().unwrap();
                
                let mut new_nick = String::new();
                io::stdin().read_line(&mut new_nick).unwrap();
                let new_nick = new_nick.trim();
                
                if new_nick.is_empty() {
                    println!("Ник не может быть пустым!");
                } else if !is_valid_nickname(new_nick) {
                    println!("Ник может содержать только буквы, цифры и символ _!");
                } else {
                    *nick = new_nick.to_string();
                    if let Err(e) = save_nickname(&nick) {
                        eprintln!("Ошибка сохранения ника: {}", e);
                    } else {
                        println!("Ник сохранен!");
                    }
                }
            }
            _ => {
                if let Ok(choice) = input.parse::<usize>() {
                    if choice >= 1 && choice <= SERVER_IPS.len() {
                        execute_commands(choice - 1, nick);
                        return true;
                    } else {
                        println!("Неверный выбор сервера!");
                    }
                } else {
                    println!("Неверный ввод!");
                }
            }
        }
        println!();
    }
}

fn main() {
    let mut nick = get_nickname();
    println!("Текущий ник: {}", nick);

    let server_selected = get_server_choice_and_maybe_change_nick(&mut nick);
    
    if server_selected {
        std::process::exit(0);
    } else {
        println!("Нажмите Enter для выхода...");
        let mut dummy = String::new();
        io::stdin().read_line(&mut dummy).unwrap();
    }
}

//updated 20.10.25
