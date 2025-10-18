mod config;

use anyhow::Result;
use config::{Config, Project};
use std::io::{self, Write};
use std::process::Command;

fn main() -> Result<()> {
    println!("🐚 BShell - Custom Project Shell");
    println!("Type 'help' for available commands\n");

    let mut config = Config::load()?;

    loop {
        print!("bshell> ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        let input = input.trim();
        if input.is_empty() {
            continue;
        }

        let parts: Vec<&str> = input.split_whitespace().collect();
        let command = parts[0];
        let args = &parts[1..];

        match command {
            "exit" | "quit" => {
                println!("Goodbye! 👋");
                break;
            }
            "help" => show_help(),
            "list" | "ls" => list_projects(&config),
            "add" => {
                if let Err(e) = add_project(&mut config, args) {
                    eprintln!("❌ Error: {}", e);
                }
            }
            "remove" | "rm" => {
                if let Err(e) = remove_project(&mut config, args) {
                    eprintln!("❌ Error: {}", e);
                }
            }
            "goto" | "cd" => {
                if let Err(e) = goto_project(&config, args) {
                    eprintln!("❌ Error: {}", e);
                }
            }
            "run" => {
                if let Err(e) = run_project(&config, args) {
                    eprintln!("❌ Error: {}", e);
                }
            }
            "info" => {
                if let Err(e) = show_project_info(&config, args) {
                    eprintln!("❌ Error: {}", e);
                }
            }
            "config" => {
                if let Ok(path) = Config::config_file_path() {
                    println!("📁 Config file: {}", path.display());
                }
            }
            _ => {
                // Try to execute as a project shortcut
                if let Some(project) = config.get_project(command) {
                    println!("📂 Navigating to: {}", project.path);
                    if let Some(run_cmd) = &project.run_command {
                        println!("▶️  Running: {}", run_cmd);
                        execute_command(&project.path, run_cmd);
                    }
                } else {
                    eprintln!(
                        "❌ Unknown command: '{}'. Type 'help' for available commands.",
                        command
                    );
                }
            }
        }
    }

    Ok(())
}

fn show_help() {
    println!("\n📚 Available Commands:");
    println!("  help                          - Show this help message");
    println!("  list, ls                      - List all projects");
    println!("  add <name> <path> [run_cmd]   - Add a new project");
    println!("  remove <name>, rm <name>      - Remove a project");
    println!("  goto <name>, cd <name>        - Navigate to project directory");
    println!("  run <name>                    - Run a project's command");
    println!("  info <name>                   - Show project information");
    println!("  <name>                        - Navigate to and run project");
    println!("  config                        - Show config file location");
    println!("  exit, quit                    - Exit the shell");
    println!();
}

fn list_projects(config: &Config) {
    if config.projects.is_empty() {
        println!("📭 No projects configured yet.");
        println!("   Add one with: add <name> <path> [run_command]");
        return;
    }

    println!("\n📋 Configured Projects:");
    for (name, project) in &config.projects {
        println!("  🔹 {}", name);
        println!("     Path: {}", project.path);
        if let Some(cmd) = &project.run_command {
            println!("     Run:  {}", cmd);
        }
        if let Some(desc) = &project.description {
            println!("     Info: {}", desc);
        }
        println!();
    }
}

fn add_project(config: &mut Config, args: &[&str]) -> Result<()> {
    if args.len() < 2 {
        anyhow::bail!("Usage: add <name> <path> [run_command]");
    }

    let name = args[0].to_string();
    let path = args[1].to_string();
    let run_command = if args.len() > 2 {
        Some(args[2..].join(" "))
    } else {
        None
    };

    let project = Project {
        name: name.clone(),
        path,
        run_command,
        description: None,
    };

    config.add_project(name.clone(), project);
    config.save()?;

    println!("✅ Project '{}' added successfully!", name);
    Ok(())
}

fn remove_project(config: &mut Config, args: &[&str]) -> Result<()> {
    if args.is_empty() {
        anyhow::bail!("Usage: remove <name>");
    }

    let name = args[0];
    if let Some(project) = config.remove_project(name) {
        config.save()?;
        println!("✅ Project '{}' removed successfully!", project.name);
    } else {
        anyhow::bail!("Project '{}' not found", name);
    }

    Ok(())
}

fn goto_project(config: &Config, args: &[&str]) -> Result<()> {
    if args.is_empty() {
        anyhow::bail!("Usage: goto <name>");
    }

    let name = args[0];
    if let Some(project) = config.get_project(name) {
        println!("📂 Project path: {}", project.path);
        println!("💡 To open in explorer: explorer \"{}\"", project.path);

        // On Windows, we can try to open the directory
        #[cfg(target_os = "windows")]
        {
            Command::new("explorer").arg(&project.path).spawn().ok();
        }
    } else {
        anyhow::bail!("Project '{}' not found", name);
    }

    Ok(())
}

fn run_project(config: &Config, args: &[&str]) -> Result<()> {
    if args.is_empty() {
        anyhow::bail!("Usage: run <name>");
    }

    let name = args[0];
    if let Some(project) = config.get_project(name) {
        if let Some(run_cmd) = &project.run_command {
            println!("▶️  Running '{}' in {}", run_cmd, project.path);
            execute_command(&project.path, run_cmd);
        } else {
            anyhow::bail!("No run command configured for project '{}'", name);
        }
    } else {
        anyhow::bail!("Project '{}' not found", name);
    }

    Ok(())
}

fn show_project_info(config: &Config, args: &[&str]) -> Result<()> {
    if args.is_empty() {
        anyhow::bail!("Usage: info <name>");
    }

    let name = args[0];
    if let Some(project) = config.get_project(name) {
        println!("\n📋 Project: {}", project.name);
        println!("   Path: {}", project.path);
        if let Some(cmd) = &project.run_command {
            println!("   Run:  {}", cmd);
        }
        if let Some(desc) = &project.description {
            println!("   Info: {}", desc);
        }
        println!();
    } else {
        anyhow::bail!("Project '{}' not found", name);
    }

    Ok(())
}

fn execute_command(working_dir: &str, command: &str) {
    #[cfg(target_os = "windows")]
    let shell = "cmd";
    #[cfg(target_os = "windows")]
    let shell_arg = "/C";

    #[cfg(not(target_os = "windows"))]
    let shell = "sh";
    #[cfg(not(target_os = "windows"))]
    let shell_arg = "-c";

    let result = Command::new(shell)
        .arg(shell_arg)
        .arg(command)
        .current_dir(working_dir)
        .spawn();

    match result {
        Ok(mut child) => match child.wait() {
            Ok(status) => {
                if status.success() {
                    println!("✅ Command completed successfully");
                } else {
                    eprintln!("⚠️  Command exited with status: {}", status);
                }
            }
            Err(e) => eprintln!("❌ Error waiting for command: {}", e),
        },
        Err(e) => eprintln!("❌ Failed to execute command: {}", e),
    }
}
