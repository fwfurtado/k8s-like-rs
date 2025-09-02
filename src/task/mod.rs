use byte_unit::Byte;
use chrono::{DateTime, Utc};

mod state;
pub use state::State;

mod event;
pub use event::*;

pub type PortSet = std::collections::HashSet<u16>;

#[derive(Debug, Clone)]
pub struct Task {
    pub id: uuid::Uuid,
    pub container_id: String,
    pub name: String,
    pub state: State,
    pub image: String,
    pub cpu: f64,
    pub memory: Byte,
    pub disk: Byte,
    pub exposed_ports: PortSet,
    pub port_bindings: std::collections::HashMap<String, String>,
    pub start_time: DateTime<Utc>,
    pub finish_time: Option<DateTime<Utc>>,
}
