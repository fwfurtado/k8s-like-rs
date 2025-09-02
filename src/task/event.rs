use crate::task::{State, Task};
use chrono::{DateTime, Utc};

#[derive(Debug)]
pub struct TaskEvent {
    pub id: uuid::Uuid,
    pub state: State,
    pub timestamp: DateTime<Utc>,
    pub task: Task,
}
