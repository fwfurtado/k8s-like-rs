use std::collections::{HashMap, VecDeque};
use uuid::Uuid;
use crate::task::Task;

#[derive(Debug)]
pub struct Worker {
    pub name: String,
    pub queue: VecDeque<Uuid>,
    pub storage: HashMap<Uuid, Task>,
    pub task_count: u64,
}


impl Worker {
    pub fn collect_stats(&self) {
        println!("I will collect stats")
    }

    pub fn run_task(&self) {
        println!("I will start or stop a task")
    }

    pub fn start_task(&self) {
        println!("I will start a task")
    }
    
    pub fn stop_task(&self) {
        println!("I will stop a task")
    }
}