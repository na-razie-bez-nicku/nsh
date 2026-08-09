use colored::Colorize;
use console::{Key::Unknown, Term};
use nix::sys::signal::{SigHandler, Signal, signal};
use std::{
    collections::HashMap,
    io::{Write, stdout},
};
use users::{get_current_uid, get_user_by_uid, os::unix::UserExt};

mod shell;

extern "C" fn handle_signal(_: i32) {}

fn main() {
    unsafe {
        signal(Signal::SIGINT, SigHandler::Handler(handle_signal)).unwrap();
    }

    let hostname = match hostname::get() {
        Ok(hostname) => hostname,
        Err(error) => panic!("Error while getting hostname: {}", error),
    };
    let user = get_user_by_uid(get_current_uid()).unwrap();

    let mut aliases: HashMap<String, String> = HashMap::new();
    let mut current_dir = std::env::current_dir().unwrap_or(user.home_dir().to_path_buf());
    let mut directory: String;

    let mut last_exitcode = 0;

    let mut env: HashMap<String, String> = std::env::vars().collect();

    let mut buf: String = String::new();

    let mut history = match std::fs::read_to_string(
        user.home_dir().to_str().unwrap().to_owned() + "/.nsh_history",
    ) {
        Err(_) => Vec::new(),
        Ok(content) => content.split("\n").map(String::from).collect(),
    };

    let nsh_rc =
        match std::fs::read_to_string(user.home_dir().to_str().unwrap().to_owned() + "/.nshrc") {
            Err(_) => {
                std::fs::write(
                    user.home_dir().to_str().unwrap().to_owned() + "/.nshrc",
                    String::new(),
                )
                .unwrap();
                String::new()
            }
            Ok(content) => content,
        };

    nsh_rc.lines().for_each(|line| {
        shell::handle_command(line, &mut aliases, &mut current_dir, &mut env);
    });

    loop {
        directory = String::from(current_dir.to_str().unwrap());

        if current_dir
            .to_str()
            .unwrap()
            .starts_with(user.home_dir().to_str().unwrap())
        {
            directory =
                String::from("~") + directory.trim_start_matches(user.home_dir().to_str().unwrap());
        }

        if last_exitcode == 0 {
            print!(
                "{}@{} {}> ",
                user.name().to_string_lossy().bold().bright_blue(),
                hostname.to_string_lossy(),
                directory.bright_yellow()
            );
        } else {
            print!(
                "{}@{} {} {}> ",
                user.name().to_string_lossy().bold().bright_blue(),
                hostname.to_string_lossy(),
                directory.bright_yellow(),
                ("[".to_owned() + &last_exitcode.to_string().bold() + "]").red()
            );
        }

        let _ = stdout().flush();

        // let _ = stdin().read_line(&mut buf);

        let term = Term::stdout();

        let mut cmd_history_index = history.len();

        let mut curr_buf = String::new();

        loop {
            let key = term.read_key().unwrap_or(Unknown);

            match key {
                console::Key::ArrowLeft => {}
                console::Key::ArrowRight => {}
                console::Key::ArrowUp => {
                    if cmd_history_index == history.len() {
                        curr_buf = buf.clone();
                    }
                    if cmd_history_index > 0 {
                        cmd_history_index -= 1;

                        let mut clear_string = String::new();

                        for _ in buf.chars() {
                            clear_string.push('\x08')
                        }
                        for _ in buf.chars() {
                            clear_string.push(' ')
                        }
                        for _ in buf.chars() {
                            clear_string.push('\x08')
                        }

                        print!("{}", clear_string);

                        buf = history.get(cmd_history_index).unwrap().to_string();

                        print!("{}", buf);
                        let _ = stdout().flush();
                    }
                }
                console::Key::ArrowDown => {
                    if cmd_history_index < history.len() {
                        cmd_history_index += 1;

                        let mut clear_string = String::new();

                        for _ in buf.chars() {
                            clear_string.push('\x08')
                        }
                        for _ in buf.chars() {
                            clear_string.push(' ')
                        }
                        for _ in buf.chars() {
                            clear_string.push('\x08')
                        }

                        print!("{}", clear_string);

                        if cmd_history_index == history.len() {
                            buf = curr_buf.clone();
                        } else {
                            buf = history.get(cmd_history_index).unwrap().to_string();
                        }

                        print!("{}", buf);
                        let _ = stdout().flush();
                    }
                }
                console::Key::Enter => {
                    println!();
                    history.push(buf.clone());

                    let history_string = history.join("\n");

                    let _ = std::fs::write(
                        user.home_dir().to_str().unwrap().to_owned() + "/.nsh_history",
                        history_string,
                    );

                    break;
                }
                console::Key::Backspace => {
                    if buf.len() > 0 {
                        buf.pop();
                        print!("\x08 \x08");
                        let _ = stdout().flush();
                        buf = buf.clone();
                    }
                }
                console::Key::Tab => {}
                console::Key::Del => {}
                console::Key::Shift => {}
                console::Key::Char(char) => {
                    buf.push(char);
                    print!("{}", char);
                    let _ = stdout().flush();
                    buf = buf.clone();
                }
                console::Key::CtrlC => {}
                _ => {}
            }

            // let char = match term.read_char() {
            //     Ok(char) => char,
            //     Err(_) => '\0',
            // };

            // if char == '\n' {
            //     break;
            // }

            // if char != '\0' {
            //     buf.push(char);
            // }

            // print!("{}", char);

            // stdout().flush();
        }

        if buf.trim() == "" {
            buf.clear();
            continue;
        }

        buf = String::from(buf.trim_end_matches('\n'));

        last_exitcode = shell::handle_command(&buf, &mut aliases, &mut current_dir, &mut env);

        buf.clear();
    }
}
