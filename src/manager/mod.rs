use crate::task::{Task, TaskEvent};
use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
pub struct Manager {
    pub pending: VecDeque<usize>,
    pub task_db: HashMap<String, Task>,
    pub event_db: HashMap<String, TaskEvent>,
    pub workers: Vec<String>,
    pub worker_task_map: HashMap<String, uuid::Uuid>,
    pub task_worker_map: HashMap<uuid::Uuid, String>,
}


impl Manager {

    pub fn select_worker(&self){
        println!("I will select an appropriate worker")
    }

    pub fn update_tasks(&self) {
        println!("I will update tasks");
    }

    pub fn send_work(&self) {
        println!("I will send work to workers");
    }
}