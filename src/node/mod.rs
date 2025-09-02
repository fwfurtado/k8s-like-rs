use std::net::IpAddr;
use byte_unit::Byte;

#[derive(Debug)]
pub struct Node {
    pub name: String,
    pub ip: IpAddr,
    pub cores: i64,
    pub memory: Byte,
    pub memory_allocated: Byte,
    pub disk: Byte,
    pub disk_allocated: Byte,
    pub role: Role,
    pub task_count: u64,
}


#[derive(Debug)]
pub enum Role {
    Worker,
    Manager,
}