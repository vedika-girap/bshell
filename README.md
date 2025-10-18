# BShell 🐚

A custom shell for managing and quickly accessing your favorite projects.

## Features

- **Quick Navigation**: Jump to your favorite projects with custom shortcuts
- **Project Running**: Execute project commands with a single command
- **Configuration Management**: Store all your projects in a simple config file
- **Cross-platform**: Works on Windows, Linux, and macOS

## Installation

```bash
cargo build --release
```

The binary will be available at `target/release/bshell` (or `target/release/bshell.exe` on Windows).

## Usage

Run the shell:

```bash
cargo run
# or
./target/release/bshell
```

### Commands

| Command                        | Description                                | Example                                 |
| ------------------------------ | ------------------------------------------ | --------------------------------------- |
| `help`                         | Show available commands                    | `help`                                  |
| `list` or `ls`                 | List all configured projects               | `list`                                  |
| `add <name> <path> [run_cmd]`  | Add a new project                          | `add myapp C:\projects\myapp cargo run` |
| `remove <name>` or `rm <name>` | Remove a project                           | `remove myapp`                          |
| `goto <name>` or `cd <name>`   | Navigate to project (opens in explorer)    | `goto myapp`                            |
| `run <name>`                   | Run the project's command                  | `run myapp`                             |
| `info <name>`                  | Show project information                   | `info myapp`                            |
| `<name>`                       | Navigate to and run project in one command | `myapp`                                 |
| `config`                       | Show config file location                  | `config`                                |
| `exit` or `quit`               | Exit the shell                             | `exit`                                  |

## Examples

### Adding a Rust project:

```
bshell> add rustapp D:\projects\rustapp cargo run
✅ Project 'rustapp' added successfully!
```

### Adding a Node.js project:

```
bshell> add webapp C:\projects\webapp npm start
✅ Project 'webapp' added successfully!
```

### Adding a Python project:

```
bshell> add pyapp D:\projects\pyapp python main.py
✅ Project 'pyapp' added successfully!
```

### Listing all projects:

```
bshell> list

📋 Configured Projects:
  🔹 rustapp
     Path: D:\projects\rustapp
     Run:  cargo run

  🔹 webapp
     Path: C:\projects\webapp
     Run:  npm start

  🔹 pyapp
     Path: D:\projects\pyapp
     Run:  python main.py
```

### Quick access - navigate and run:

```
bshell> rustapp
📂 Navigating to: D:\projects\rustapp
▶️  Running: cargo run
```

### Just navigate to a project:

```
bshell> goto webapp
📂 Project path: C:\projects\webapp
💡 To open in explorer: explorer "C:\projects\webapp"
```

### Just run a project:

```
bshell> run pyapp
▶️  Running 'python main.py' in D:\projects\pyapp
```

## Configuration

The configuration file is stored at:

- **Windows**: `C:\Users\<username>\AppData\Roaming\bshell\bshell\config.toml`
- **Linux**: `~/.config/bshell/config.toml`
- **macOS**: `~/Library/Application Support/com.bshell.bshell/config.toml`

You can manually edit this file to add more details like descriptions:

```toml
[projects.myapp]
name = "myapp"
path = "C:\\projects\\myapp"
run_command = "cargo run"
description = "My awesome Rust application"
```

## Tips

1. **Add all your favorite projects** during setup for quick access later
2. **Use short names** for projects you access frequently (e.g., `web`, `api`, `cli`)
3. **Set up run commands** for projects you frequently test or run
4. **Use the shortcut** - just type the project name to navigate and run it immediately

## License

MIT
