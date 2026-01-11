use std::io::{self,Write};

struct Task {
    id: u32,
    description: String,
    completed: bool,
}

struct TaskList {
    tasks: Vec<Task>,
}

impl TaskList {
    fn new() -> Self {
        Self { tasks: Vec::new() }
    }

    fn add(&mut self, description: String) {
        let id = self.tasks.len() as u32 + 1;
        let task = Task {
            id,
            description,
            completed: false,
        };
        self.tasks.push(task);
        println!("Task {} added", id);
    }

    fn list(&self) {
        for task in &self.tasks {
            let status = if task.completed { "✅" } else { "❌" };
            println!("{}: {} [{}]", task.id, task.description, status);
        }
    }

    fn complete(&mut self, id: u32) {
        if let Some(task) = self.tasks.iter_mut().find(|t| t.id == id) {
            task.completed = true;  
            println!("Task {} completed", id);
        } else {
            println!("Task {} not found", id);
        }
    }

    fn remove(&mut self, id: u32) {
        if let Some(index) = self.tasks.iter().position(|t| t.id == id) {
            self.tasks.remove(index);
            println!("Task {} removed", id);
        } else {
            println!("Task {} not found", id);
        }
    }
}
enum Command{
    Add(String),
    List,
    Done(u32),
    Remove(u32),
    Quit,
    Invalid,

}

fn parse_command(input:&str) -> Command{
    let mut parts = input.split_whitespace();
    match parts.next() {
        Some("add") => {
            let desc = parts.collect::<Vec<_>>().join(" ");
            Command::Add(desc)
        }
        Some("list") => Command::List,
        Some("done") => {
            parts.next()
                .and_then(|n| n.parse().ok())
                .map(Command::Done)
                .unwrap_or(Command::Invalid)
        }
        Some("quit") => Command::Quit,
        _ => Command::Invalid,
    }
    }
    
  

    fn main() {
        let mut tasks = TaskList::new();
    
        loop {
            print!("> ");
            io::stdout().flush().unwrap();
    
            let mut input = String::new();
            io::stdin().read_line(&mut input).unwrap();
    
            let command = parse_command(input.trim());
    
            match command {
                Command::Add(desc) => tasks.add(desc),
                Command::List => tasks.list(),
                Command::Done(id) => tasks.complete(id),
                Command::Remove(id) => tasks.remove(id),
                Command::Quit => break,
                Command::Invalid => println!("Invalid command"),
            }
        }
    }
