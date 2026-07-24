# nsh

`nsh` is a lightweight Unix shell written in Rust, designed to provide a fast and simple command-line experience.

> [!WARNING]
> `nsh` is still in early development. It is not recommended to use it as your primary shell.
> Expect bugs, missing features, and breaking changes.

## How to install 

### Installation

- Rust
- Cargo
- Git

Install the latest version directly from GitHub:

```sh
cargo install --git https://github.com/na-razie-bez-nicku/nsh
```

After installation, run:

```sh
nsh
```

## Built-in commands

Here is a list of all built-in commands:

- `echo` - Sends text to standard output or to a file using operators like `>` or `>>`
  - Examples:
    - `echo Hello, World!`
    - `echo Hello, World! > hello.txt`
    - `echo "echo Hello, World! >> hello.txt" >> hello.txt`
- `exit` - Closes the shell session
  - Examples:
    - `exit`
- `alias` - Creates a command alias
  - Examples:
    - `alias myalias ls`
    - `alias hello "echo Hello, World!"`
- `cd` - Changes directory
  - Examples:
    - `cd /home`
- `ls` - Lists all files and subdirectories in the current (or specified) directory
  - Examples:
    - `ls`
    - `ls /home/user/Projects`
    - `ls "tiny cinema"`
- `export` - Creates or updates an environment variable for the current shell session
  - Examples:
    - `export hi "echo Hello"`
    - `export hi`
    - `export api_key "XXXXXXXXXXXXX.XXXX.X.XXXXXX"`
- `unset` - Removes an environment variable from the current session (by name)
  - Examples:
    - `unset hi`
    - `unset api_key`

> [!NOTE]
> Of course, it can also run programs from PATH and via a given path like `/bin/fish` or `./program` (at the moment PATH is system-wide, meaning you can't change PATH using `export`)