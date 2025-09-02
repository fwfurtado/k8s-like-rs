use chrono::Utc;
use k8s_like_rs::manager::Manager;
use k8s_like_rs::node::{Node, Role};
use k8s_like_rs::task::{State, Task, TaskEvent};
use k8s_like_rs::worker::Worker;
use std::collections::{HashMap, HashSet, VecDeque};
use std::net::{IpAddr, Ipv4Addr};
use byte_unit::Byte;
use uuid::Uuid;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    let task = Task {
        id: Uuid::now_v7(),
        container_id: "1234".to_string(),
        name: "task1".to_string(),
        state: State::Pending,
        image: "alpine".to_string(),
        cpu: 0.1,
        memory: Byte::parse_str("500Mib", true)?,
        disk: Byte::parse_str("1Gib", true)?,
        exposed_ports: HashSet::new(),
        port_bindings: HashMap::new(),
        start_time: Utc::now(),
        finish_time: None,
    };
    
    println!("TASK => {:#?}", task);

    let task_event = TaskEvent {
        id: Uuid::now_v7(),
        state: State::Pending,
        task,
        timestamp: Utc::now(),
    };
    
    println!("TASK EVENT => {:#?}", task_event);

    let worker = Worker {
        name: "worker1".to_string(),
        queue: VecDeque::new(),
        storage: HashMap::new(),
        task_count: 0,
    };
    
    println!("WORKER => {:#?}", worker);

    worker.collect_stats();
    worker.run_task();
    worker.start_task();
    worker.stop_task();

    let manager = Manager {
        pending: VecDeque::new(),
        task_db: HashMap::new(),
        event_db: HashMap::new(),
        workers: vec![],
        worker_task_map: HashMap::new(),
        task_worker_map: HashMap::new(),
    };

    println!("MANAGER => {:#?}", manager);
    
    manager.select_worker();
    manager.update_tasks();
    manager.send_work();

    let node = Node {
        name: "node1".to_string(),
        ip: IpAddr::V4(Ipv4Addr::BROADCAST),
        cores: 8,
        memory: Byte::parse_str("4Gib", true)?,
        memory_allocated: Byte::parse_str("500mib", true)?,
        disk: Byte::parse_str("20Gib", true)?,
        disk_allocated: Byte::parse_str("1Gib", true)?,
        role: Role::Worker,
        task_count: 0,
    };
    
    println!("NODE => {:#?}", node);
    
    Ok(())
}
