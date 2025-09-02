
#[derive(Debug, Clone)]
pub enum State {
    Pending,
    Scheduled,
    Running,
    Completed,
    Failed,
}