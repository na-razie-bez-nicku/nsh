mod cmd;

use cmd::cmd::{CommandStruct, Redirect};
use colored::Colorize;
use nix::sys::signal::{SigHandler, Signal, signal};
use std::collections::HashMap;
use std::fs::{canonicalize, metadata};
use std::io::{BufRead, BufReader, Write, stdout};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio, exit};
use std::thread;

use crate::shell::cmd::cmd::Redirect::Append;

#[derive(PartialEq)]
enum TokenType {
    CmdArgs,

    Semicolon,

    OutputRedirect,
    AppendRedirect,
    Pipe,
}

struct Token(TokenType, String);

fn out_println(cmd: &mut CommandStruct, text: String, current_dir: &mut PathBuf) {
    match &cmd.stdout {
        Redirect::Truncate(path) => {
            if path.starts_with("/") {
                let _ = std::fs::write(path, text + "\n");
            } else {
                let _ = std::fs::write(
                    current_dir.to_str().unwrap().to_owned() + "/" + path,
                    text + "\n",
                );
            }

            cmd.stdout = Append((*path).clone());
        }
        Redirect::Append(path) => {
            if path.starts_with("/") {
                let _ = std::fs::write(
                    path,
                    std::fs::read_to_string(path).unwrap_or_default() + &text + "\n",
                );
            } else {
                let _ = std::fs::write(
                    current_dir.to_str().unwrap().to_owned() + "/" + path,
                    std::fs::read_to_string(path).unwrap_or_default() + &text + "\n",
                );
            }
        }
        Redirect::Console => {
            println!("{}", text);
            let _ = stdout().flush();
        }
    }
}

fn out_print(cmd: &mut CommandStruct, text: String, current_dir: &mut PathBuf) {
    match &cmd.stdout {
        Redirect::Truncate(path) => {
            if path.starts_with("/") {
                let _ = std::fs::write(path, text);
            } else {
                let _ = std::fs::write(current_dir.to_str().unwrap().to_owned() + "/" + path, text);
            }

            cmd.stdout = Append((*path).clone());
        }
        Redirect::Append(path) => {
            if path.starts_with("/") {
                let _ = std::fs::write(
                    path,
                    std::fs::read_to_string(path).unwrap_or_default() + &text,
                );
            } else {
                let _ = std::fs::write(
                    current_dir.to_str().unwrap().to_owned() + "/" + path,
                    std::fs::read_to_string(path).unwrap_or_default() + &text,
                );
            }
        }
        Redirect::Console => {
            print!("{}", text);
            let _ = stdout().flush();
        }
    }
}

fn execute(
    mut cmd: CommandStruct,
    program_env: HashMap<String, String>,
    aliases: &mut HashMap<String, String>,
    current_dir: &mut PathBuf,
    system_env: &mut HashMap<String, String>,
) -> i32 {
    let args = cmd.args.clone();

    let program = &args[0];

    return match program.as_str() {
        "echo" => {
            out_println(&mut cmd, args[1..].join(" "), current_dir);
            0
        }
        "exit" => {
            exit(0);
        }
        "alias" => {
            let alias = args.get(1);
            let command = args.get(2);
            match alias {
                None => -1,
                Some(alias) => match command {
                    None => -1,
                    Some(command) => {
                        aliases.insert((*alias).clone(), (*command).clone());
                        0
                    }
                },
            }
        }
        "cd" => {
            let path = match args.get(1) {
                None => return -1,
                Some(path) => path,
            };

            if path.starts_with("/") {
                current_dir.clear();
                current_dir.push(path);
                return 0;
            }

            let path = match canonicalize(String::from(current_dir.to_str().unwrap()) + "/" + path)
            {
                Err(error) => {
                    println!("{}", error);
                    return 1;
                }
                Ok(path) => path,
            };

            current_dir.clear();
            current_dir.push(path);

            0
        }
        "ls" => {
            if args.len() > 1 {
                if args[1].starts_with("/") {
                    let res = match std::fs::read_dir(args[1].clone()) {
                        Err(error) => {
                            println!("{}", error);
                            return 1;
                        }
                        Ok(res) => res,
                    };

                    for entry in res {
                        let file = match entry {
                            Err(error) => {
                                println!("{}", error);
                                return -1;
                            }
                            Ok(entry) => entry,
                        };

                        if file.metadata().unwrap().is_dir() {
                            println!(
                                "{}",
                                String::from(file.file_name().to_str().unwrap())
                                    .bold()
                                    .blue()
                            );
                        } else if file.metadata().unwrap().is_symlink() {
                            println!(
                                "{}",
                                String::from(file.file_name().to_str().unwrap())
                                    .bold()
                                    .black()
                            );
                        } else {
                            println!("{}", file.file_name().to_str().unwrap());
                        }
                    }
                } else {
                    let res = match std::fs::read_dir(
                        current_dir.to_str().unwrap().to_owned() + "/" + &args[1].clone(),
                    ) {
                        Err(error) => {
                            println!("{}", error);
                            return 1;
                        }
                        Ok(res) => res,
                    };

                    for entry in res {
                        let file = match entry {
                            Err(error) => {
                                println!("{}", error);
                                return -1;
                            }
                            Ok(entry) => entry,
                        };

                        if file.metadata().unwrap().is_dir() {
                            println!(
                                "{}",
                                String::from(file.file_name().to_str().unwrap())
                                    .bold()
                                    .blue()
                            );
                        } else if file.metadata().unwrap().is_symlink() {
                            println!(
                                "{}",
                                String::from(file.file_name().to_str().unwrap())
                                    .bold()
                                    .black()
                            );
                        } else {
                            println!("{}", file.file_name().to_str().unwrap());
                        }
                    }
                }
            } else {
                let res = match std::fs::read_dir(current_dir) {
                    Err(error) => {
                        println!("{}", error);
                        return 1;
                    }
                    Ok(res) => res,
                };

                for entry in res {
                    let file = match entry {
                        Err(error) => {
                            println!("{}", error);
                            return -1;
                        }
                        Ok(entry) => entry,
                    };

                    if file.metadata().unwrap().is_dir() {
                        println!(
                            "{}",
                            String::from(file.file_name().to_str().unwrap())
                                .bold()
                                .blue()
                        );
                    } else if file.metadata().unwrap().is_symlink() {
                        println!(
                            "{}",
                            String::from(file.file_name().to_str().unwrap())
                                .bold()
                                .black()
                        );
                    } else {
                        println!("{}", file.file_name().to_str().unwrap());
                    }
                }
            }

            0
        }
        // "clear" => {
        //     print!("{esc}[2J{esc}[1;1H", esc = 27 as char);
        //     0
        // }
        "set" => {
            if args.len() < 2 {
                println!("nsh: set: not enough arguments");
                return -1;
            }

            if system_env.contains_key(&args[1]) {
                system_env.remove(&args[1]);
            }

            system_env.insert(
                args[1].clone(),
                args.get(2).unwrap_or(&String::new()).clone(),
            );

            0
        }
        "unset" => {
            if args.len() < 2 {
                println!("nsh: unset: not enough arguments");
                return -1;
            }

            if system_env.contains_key(&args[1]) {
                system_env.remove(&args[1]);
            }

            0
        }
        _ => {
            let path = match program_env.get("PATH") {
                None => {
                    println!("nsh: PATH not set");
                    return -1;
                }
                Some(path) => path.split(":").collect::<Vec<&str>>(),
            };

            let mut command_path: String = String::new();

            let mut found = false;

            for p in path {
                let full_path = p.to_owned() + "/" + program;

                if metadata(&full_path).is_ok() {
                    command_path = full_path;
                    found = true;
                    break;
                }
            }

            if !found {
                println!("nsh: Unknown command: {}", program);
                return -1;
            }

            unsafe {
                return if cmd.stdout == Redirect::Console {
                    let status = Command::new(command_path)
                        .args(args[1..].iter())
                        .stdin(Stdio::inherit())
                        .stdout(Stdio::inherit())
                        .stderr(Stdio::inherit())
                        .envs(program_env)
                        .pre_exec(|| {
                            signal(Signal::SIGINT, SigHandler::SigDfl).unwrap();
                            Ok(())
                        })
                        .status();

                    // println!();

                    match status {
                        Err(_) => {
                            println!("nsh: Unknown command: {}", program);
                            -1
                        }
                        Ok(status) => match status.code() {
                            None => 0,
                            Some(code) => code,
                        },
                    }
                } else {
                    let mut child = Command::new(command_path)
                        .args(args[1..].iter())
                        .stdin(Stdio::inherit())
                        .stdout(Stdio::piped())
                        .stderr(Stdio::piped())
                        .envs(program_env)
                        .pre_exec(|| {
                            signal(Signal::SIGINT, SigHandler::SigDfl).unwrap();
                            Ok(())
                        })
                        .spawn()
                        .unwrap();

                    let stdout = child.stdout.take().unwrap();
                    let stderr = child.stderr.take().unwrap();

                    let mut cmd1 = cmd.clone();
                    let mut cmd2 = cmd.clone();

                    let mut curdir1 = current_dir.clone();
                    let mut curdir2 = current_dir.clone();

                    let out_thread = thread::spawn(move || {
                        let reader = BufReader::new(stdout);

                        for line in reader.lines() {
                            out_println(&mut cmd1, line.unwrap(), &mut curdir1);
                        }
                    });

                    let err_thread = thread::spawn(move || {
                        let reader = BufReader::new(stderr);

                        for line in reader.lines() {
                            out_println(&mut cmd2, line.unwrap(), &mut curdir2);
                        }
                    });

                    let status = child.wait().unwrap();

                    out_thread.join().unwrap();
                    err_thread.join().unwrap();

                    // println!();

                    match status.code() {
                        None => 0,
                        Some(code) => code,
                    }

                    // return match status {
                    //     Err(_) => {
                    //         println!("nsh: Unknown command: {}", program);
                    //         -1
                    //     }
                    //     Ok(out) => out.code().unwrap(),
                    // };
                };
            }
        }
    };
}

fn tokenize(text: &str) -> Result<Vec<Token>, i32> {
    let mut i = 0;

    let mut tokens: Vec<Token> = Vec::new();

    let chars: Vec<char> = text.chars().collect();

    while i < chars.len() {
        let mut c = chars[i];

        if c == ';' {
            tokens.push(Token(TokenType::Semicolon, String::from(";")));

            i += 1;
        } else if c == '|' {
            tokens.push(Token(TokenType::Pipe, String::from("|")));

            i += 1;
        } else if c == '>' {
            if chars[i + 1] == '>' {
                tokens.push(Token(TokenType::AppendRedirect, String::from(">>")));
                i += 1;
            } else {
                tokens.push(Token(TokenType::OutputRedirect, String::from(">")));
            }

            i += 1;
        } else if c == '"' {
            let mut text = String::new();

            i += 1;

            if i >= chars.len() {
                println!("nsh: Syntax error");
                return Err(-1);
            }

            c = chars[i];

            while c != '"' {
                text.push(c);
                i += 1;
                if i >= chars.len() {
                    println!("nsh: Syntax error");
                    return Err(-1);
                }
                c = chars[i];
            }

            tokens.push(Token(TokenType::CmdArgs, text));

            i += 1;
        } else if c == ' ' {
            // Do nothing

            i += 1;
        } else {
            let mut text = String::new();

            while c != ' ' && c != ';' && c != '|' && c != '>' {
                text.push(c);
                i += 1;
                if i >= chars.len() {
                    break;
                }
                c = chars[i];
            }

            tokens.push(Token(TokenType::CmdArgs, text));
        }
    }

    Ok(tokens)
}

pub fn handle_command(
    text: &str,
    aliases: &mut HashMap<String, String>,
    current_dir: &mut PathBuf,
    mut env: &mut HashMap<String, String>,
) -> i32 {
    let tokens: Vec<Token> = match tokenize(text) {
        Err(error) => return error,
        Ok(tokens) => tokens,
    };

    let mut env_overrides: HashMap<String, String> = env.clone();

    // let mut to_tokenize = String::new();

    // i = 0;
    // while i < tokens.len() {
    //     match tokens[i].1.find("=") {
    //         None => match aliases.get(&tokens[i].1) {
    //             None => {
    //                 to_tokenize += &tokens[i].1;
    //                 to_tokenize += " ";
    //             }
    //             Some(new) => {
    //                 to_tokenize += new;
    //                 to_tokenize += " ";
    //             }
    //         },
    //         Some(index) => {
    //             let key = String::from(&tokens[i].1[..index - 1]);
    //             let value = String::from(&tokens[i].1[index + 1..]);

    //             env.insert(key, value);
    //         }
    //     }

    //     i += 1;
    // }

    // let aliased_tokens = match tokenize(&to_tokenize) {
    //     Err(error) => return error,
    //     Ok(tokens) => tokens,
    // };

    let mut aliased_tokens = Vec::new();

    for token in tokens {
        if token.0 == TokenType::CmdArgs {
            match token.1.find("=") {
                None => {
                    if let Some(alias) = aliases.get(&token.1) {
                        let toks = match tokenize(alias) {
                            Err(error) => return error,
                            Ok(tokens) => tokens,
                        };

                        for tok in toks {
                            aliased_tokens.push(tok);
                        }
                    } else {
                        aliased_tokens.push(token);
                    }
                }
                Some(index) => {
                    let key = String::from(&token.1[..index]);
                    let value = String::from(&token.1[index + 1..]);

                    if env_overrides.contains_key(&key) {
                        env_overrides.remove(&key);
                    }

                    env_overrides.insert(key, value);
                }
            };
        } else {
            aliased_tokens.push(token);
        }
    }

    let mut aliased_env_tokens = Vec::new();

    for token in aliased_tokens {
        if token.0 == TokenType::CmdArgs {
            if token.1.starts_with("$") {
                let mut var_name = &token.1[1..];

                let mut ci = 0;

                let mut rest: Option<String> = None;

                for c in var_name.chars() {
                    if !c.is_alphanumeric() {
                        rest = Some(String::from(&var_name[ci..]));

                        var_name = &var_name[..ci];

                        break;
                    }
                    ci += 1;
                }

                if let Some(var_value) = env_overrides.get(var_name) {
                    aliased_env_tokens.push(Token(
                        TokenType::CmdArgs,
                        match rest {
                            Some(rest) => String::from(var_value.to_owned() + &rest),
                            None => String::from(&var_value.to_owned()),
                        },
                    ));
                } else {
                    aliased_env_tokens.push(Token(
                        TokenType::CmdArgs,
                        match rest {
                            Some(rest) => rest,
                            None => String::new(),
                        },
                    ));
                }
            } else {
                aliased_env_tokens.push(token);
            }
        } else {
            aliased_env_tokens.push(token);
        }
    }

    let mut cmd = CommandStruct {
        args: Vec::new(),
        stdout: Redirect::Console,
    };

    let mut i = 0;
    while i < aliased_env_tokens.len() {
        let mut token = aliased_env_tokens.get(i).unwrap();

        match token.0 {
            TokenType::CmdArgs => cmd.args.push(token.1.to_string()),
            TokenType::AppendRedirect => {
                i += 1;
                token = aliased_env_tokens.get(i).unwrap();
                match token.0 {
                    TokenType::CmdArgs => {
                        cmd.stdout = Redirect::Append(token.1.to_string());
                    }
                    TokenType::Semicolon => {
                        println!("nsh: Expected a string, but found end of the statement");
                        return -1;
                    }
                    TokenType::OutputRedirect => {
                        println!("nsh: Expected a string, but found a redirection");
                        return -1;
                    }
                    TokenType::AppendRedirect => {
                        println!("nsh: Expected a string, but found a redirection");
                        return -1;
                    }
                    TokenType::Pipe => {
                        println!("nsh: Expected a string, but found a pipe");
                        return -1;
                    }
                }
            }
            TokenType::Semicolon => todo!(),
            TokenType::OutputRedirect => {
                i += 1;
                token = aliased_env_tokens.get(i).unwrap();
                match token.0 {
                    TokenType::CmdArgs => {
                        if cmd.stdout != Redirect::Console {}
                        cmd.stdout = Redirect::Truncate(token.1.to_string());
                    }
                    TokenType::Semicolon => {
                        println!("nsh: Expected a string, but found end of the statement");
                        return -1;
                    }
                    TokenType::OutputRedirect => {
                        println!("nsh: Expected a string, but found a redirection");
                        return -1;
                    }
                    TokenType::AppendRedirect => {
                        println!("nsh: Expected a string, but found a redirection");
                        return -1;
                    }
                    TokenType::Pipe => {
                        println!("nsh: Expected a string, but found a pipe");
                        return -1;
                    }
                }
            }
            TokenType::Pipe => todo!(),
        }

        i += 1;
    }

    execute(cmd, env_overrides, aliases, current_dir, &mut env)
}
