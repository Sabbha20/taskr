mod menu;
mod models;
mod error;

use dialoguer::{Input, Select, theme::ColorfulTheme};

use crate::menu::MenuAction;
use crate::models::task::Priority;
use crate::models::task_list::TaskList;
use crate::error::TaskError;

const TASK_FILE: &str = "tasks.json";

// helper function to parse a string into a u32 id in both complete and remove commands
fn parse_id(arg: &str) -> Result<u32, TaskError> {
    arg.trim()
        .parse::<u32>()
        .map_err(|_| TaskError::ParseId(arg.to_string()))
}

fn handle_add(tasks: &mut TaskList, arg: &str, priority: Priority) -> Result<String, TaskError> {
    let id = tasks.add(arg.trim(), priority)?;
    Ok(format!("Task added with id: {id}"))
}

fn handle_edit(tasks: &mut TaskList, id: u32, arg: &str, priority: Priority) -> Result<String, TaskError> {
    tasks.edit(id, arg, priority)?;
    Ok(format!("Task {id} modified with new task: {arg} (priority)"))
}

fn handle_complete(tasks: &mut TaskList, arg: &str) -> Result<String, TaskError> {
    let id = parse_id(arg)?;
    tasks.complete(id)?;
    Ok(format!("Task {id} completed"))
}

fn handle_remove(tasks: &mut TaskList, arg: &str) -> Result<String, TaskError> {
    let id = parse_id(arg)?;
    let task = tasks.remove(id)?;
    Ok(format!("Removed: {task}"))
}

fn prompt(msg: &str) -> String {
    Input::with_theme(&ColorfulTheme::default())
        .with_prompt(msg)
        .interact_text()
        .unwrap()
}

fn select_priority() -> Priority {
    let priority_options: Vec<&str> = Priority::ALL.iter().map(|p| p.label()).collect();
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select a priority")
        .items(&priority_options)
        .default(0)
        .interact()
        .unwrap();
    Priority::ALL[selection]
}

fn main() {
    let mut tasks = match TaskList::load(TASK_FILE) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("Error while loading tasks: {e}");
            std::process::exit(1)
        }
    };

    let opt_items: Vec<&str> = MenuAction::ALL.iter().map(|a| a.label()).collect();

    loop {
        let selection = Select::with_theme(&ColorfulTheme::default())
            .with_prompt("Select an option")
            .items(&opt_items)
            .default(0)
            .interact()
            .unwrap();
        let action = MenuAction::ALL[selection];

        let result = match action {
            MenuAction::Add => {
                let title = prompt("Task title");
                let priority = select_priority();
                handle_add(&mut tasks, &title, priority)
            }
            MenuAction::Edit => {
                let id: u32 = prompt("Task id").parse().unwrap();
                let title = prompt("Task title");
                let priority = select_priority();
                handle_edit(&mut tasks, id, &title, priority)
            }
            MenuAction::Complete => {
                let id = prompt("Task id");
                handle_complete(&mut tasks, &id)
            }
            MenuAction::Remove => {
                let id = prompt("Task id");
                handle_remove(&mut tasks, &id)
            }
            MenuAction::List => {
                tasks.list();
                continue;
            }
            MenuAction::Quit => {
                println!("Exiting...");
                break;
            }
            MenuAction::ListByPriority => {
                tasks.list_by_priority();
                continue;
            }
            MenuAction::ReverseList => {
                tasks.reverse_list();
                continue;
            }
            MenuAction::ListPending => {
                tasks.list_pending();
                continue;
            }
        };
        match result {
            Ok(msg) => {
                println!("{msg}");
                if let Err(e) = tasks.save(TASK_FILE) {
                    eprintln!("Save Error: {e}");
                }
            },
            Err(e) => println!("Error: {e}"),
        }
    }
}
