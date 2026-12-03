use crate::models::task::{Priority, Task};
use crate::error::TaskError;
use std::cmp::Reverse;

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct TaskList {
    tasks: Vec<Task>,
    next_id: u32,
}

fn print_tasks(title: &str, tasks: &[&Task]) {
    println!("+{}+", "-".repeat(90));
    println!("|{:^90}|", title);
    println!("+{}+", "-".repeat(90));
    for task in tasks {
        println!("| {:<89}|", task.to_string());
    }
    println!("+{}+", "-".repeat(90));
}

impl TaskList {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: &str, priority: Priority) -> Result<u32, TaskError> {
        if title.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        let id = self.next_id;
        let task = Task::new(id, title, priority);
        self.tasks.push(task);
        self.next_id += 1;
        Ok(id)
    }

    pub fn edit(&mut self, id: u32, new_title: &str, new_priority: Priority) -> Result<(), TaskError> {
        if new_title.trim().is_empty() {
            return  Err(TaskError::EmptyTitle);
        }

        match self.tasks.iter_mut().find(|t| t.id() == id) {
            Some(t ) => {
                t.set_title(new_title);
                t.set_priority(new_priority);
                Ok(())
            }
            None => Err(TaskError::NotFound(id))
        }
        
    }

    pub fn remove(&mut self, id: u32) -> Result<Task, TaskError> {
        match self.tasks.iter().position(|t| t.id() == id) {
            Some(index) => Ok(self.tasks.remove(index)),
            None => Err(TaskError::NotFound(id)),
        }
    }

    pub fn list(&self) {
        let all_items: Vec<&Task> = self.tasks.iter().collect();
        print_tasks("Task List", &all_items);
    }

    pub fn list_by_priority(&self) {
        let mut sorted: Vec<&Task> = self.tasks.iter().collect();
        sorted.sort_by_key(|t| t.priority());
        print_tasks("Task List by Low Priority", &sorted);
    }

    pub fn reverse_list(&self) {
        let mut reversed: Vec<&Task> = self.tasks.iter().collect();
        reversed.sort_by_key(|t| Reverse(t.priority()));
        print_tasks("Task List in High Priority", &reversed);
    }

    pub fn list_pending(&self) {
        let pending_items: Vec<&Task> = self.tasks.iter().filter(|t| !t.is_done()).collect();
        print_tasks("Pending Tasks", &pending_items);
    }

    pub fn complete(&mut self, id: u32) -> Result<(), TaskError> {
        match self.tasks.iter_mut().find(|t| t.id() == id) {
            Some(task) => {
                task.mark_done();
                Ok(())
            }
            None => Err(TaskError::NotFound(id)),
        }
    }

    pub fn save(&self, path: &str) -> Result<(), TaskError> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn load(path: &str) -> Result<Self, TaskError> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::new()),
            Err(e) => return Err(TaskError::Io(e)),
        };

        serde_json::from_str(&text)
            .map_err(TaskError::Json)
    }

}

impl Default for TaskList {
    fn default() -> Self {
        Self::new()
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_title() {
        let mut task_list = TaskList::new();
        let result = task_list.add(" ", Priority::Low);
        assert!(matches!(result, Err(TaskError::EmptyTitle)));
    }

    #[test]
    fn missing_id() {
        let mut task_list = TaskList::new();
        let result = task_list.complete(99);
        assert!(matches!(result, Err(TaskError::NotFound(99))));
    }

    #[test]
    fn removed_task() {
        let mut task_list = TaskList::new();
        task_list.add("book movie show", Priority::Medium).unwrap();
        task_list.add("learn result", Priority::High).unwrap();
        let remove = task_list.remove(1).unwrap();
        assert_eq!(task_list.tasks.len(), 1);
        assert_eq!(remove.id(), 1);
    }

    #[test]
    fn complete_task() {
        let mut task_list = TaskList::new();
        task_list.add("book movie show", Priority::Medium).unwrap();
        task_list.complete(1).unwrap();
        let task = task_list.tasks.iter().find(|t| t.id() == 1).unwrap();
        assert!(task.is_done());
    }

   #[test]
fn edit_task() {
    // Arrange
    let mut task_list = TaskList::new();
    let id = task_list.add("learn rust", Priority::High).unwrap();

    assert_eq!(task_list.tasks.iter().find(|t| t.id() == id).unwrap().title(), "learn rust");

    // Act
    task_list.edit(id, "eat biriyani", Priority::Low).unwrap();

    // Assert: fresh lookup AFTER edit
    let edited = task_list.tasks.iter().find(|t| t.id() == id).unwrap();
    assert_eq!(edited.title(), "eat biriyani");
    assert_eq!(edited.priority(), Priority::Low);
}
    
}