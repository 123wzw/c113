use sysinfo::{CpuExt, DiskExt, NetworkExt, NetworksExt, ProcessExt, System, SystemExt};
use std::fs;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct CpuCore {
    pub name: String,
    pub usage: f32,
}

#[derive(Debug, Clone)]
pub struct MemoryInfo {
    pub total: u64,
    pub used: u64,
    pub free: u64,
    pub percent: f32,
}

#[derive(Debug, Clone)]
pub struct DiskIo {
    pub read_speed: u64,
    pub write_speed: u64,
}

#[derive(Debug, Clone)]
pub struct NetworkIo {
    pub rx_speed: u64,
    pub tx_speed: u64,
    pub is_docker_container: bool,
}

#[derive(Debug, Clone)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub cpu_usage: f32,
    pub memory: u64,
}

#[derive(Debug, Clone)]
pub enum KillResult {
    Success,
    ProcessNotFound,
    Failed(String),
}

pub struct SystemMonitor {
    system: System,
    last_disk_update: Instant,
    last_read_bytes: u64,
    last_write_bytes: u64,
    last_network_update: Instant,
    last_rx_bytes: u64,
    last_tx_bytes: u64,
    is_docker_container: bool,
}

impl SystemMonitor {
    pub fn new() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        
        let (last_read_bytes, last_write_bytes) = Self::get_disk_io(&system);
        let (last_rx_bytes, last_tx_bytes) = Self::get_network_io(&system);
        let is_docker_container = Self::check_docker_container();
        
        Self {
            system,
            last_disk_update: Instant::now(),
            last_read_bytes,
            last_write_bytes,
            last_network_update: Instant::now(),
            last_rx_bytes,
            last_tx_bytes,
            is_docker_container,
        }
    }

    fn check_docker_container() -> bool {
        if fs::metadata("/.dockerenv").is_ok() {
            return true;
        }
        if let Ok(content) = fs::read_to_string("/proc/1/cgroup") {
            if content.contains("docker") || content.contains("kubepods") || content.contains("containerd") {
                return true;
            }
        }
        false
    }

    fn get_disk_io(system: &System) -> (u64, u64) {
        let mut total_read = 0;
        let mut total_write = 0;
        
        for disk in system.disks() {
            total_read += disk.total_read_bytes();
            total_write += disk.total_written_bytes();
        }
        
        (total_read, total_write)
    }

    fn get_network_io(system: &System) -> (u64, u64) {
        let mut total_rx = 0;
        let mut total_tx = 0;
        
        for (_, network) in system.networks() {
            if !network.name().starts_with("lo") && !network.name().starts_with("docker") && !network.name().starts_with("veth") {
                total_rx += network.total_received();
                total_tx += network.total_transmitted();
            }
        }
        
        (total_rx, total_tx)
    }

    pub fn refresh(&mut self) {
        self.system.refresh_all();
    }

    pub fn get_cpu_cores(&self) -> Vec<CpuCore> {
        self.system.cpus()
            .iter()
            .enumerate()
            .map(|(i, cpu)| CpuCore {
                name: format!("Core {}", i),
                usage: cpu.cpu_usage(),
            })
            .collect()
    }

    pub fn get_cpu_average(&self) -> f32 {
        self.system.global_cpu_info().cpu_usage()
    }

    pub fn get_memory(&self) -> MemoryInfo {
        let total = self.system.total_memory();
        let used = self.system.used_memory();
        let free = self.system.free_memory();
        let percent = if total > 0 { (used as f32 / total as f32) * 100.0 } else { 0.0 };
        
        MemoryInfo {
            total,
            used,
            free,
            percent,
        }
    }

    pub fn get_disk_io(&mut self) -> DiskIo {
        let (current_read, current_write) = Self::get_disk_io(&self.system);
        let elapsed = self.last_disk_update.elapsed();
        
        let read_speed = if elapsed.as_secs_f64() > 0.0 {
            ((current_read.saturating_sub(self.last_read_bytes)) as f64 / elapsed.as_secs_f64()) as u64
        } else {
            0
        };
        
        let write_speed = if elapsed.as_secs_f64() > 0.0 {
            ((current_write.saturating_sub(self.last_write_bytes)) as f64 / elapsed.as_secs_f64()) as u64
        } else {
            0
        };
        
        self.last_disk_update = Instant::now();
        self.last_read_bytes = current_read;
        self.last_write_bytes = current_write;
        
        DiskIo {
            read_speed,
            write_speed,
        }
    }

    pub fn get_network_io(&mut self) -> NetworkIo {
        let (current_rx, current_tx) = Self::get_network_io(&self.system);
        let elapsed = self.last_network_update.elapsed();
        
        let rx_speed = if elapsed.as_secs_f64() > 0.0 {
            ((current_rx.saturating_sub(self.last_rx_bytes)) as f64 / elapsed.as_secs_f64()) as u64
        } else {
            0
        };
        
        let tx_speed = if elapsed.as_secs_f64() > 0.0 {
            ((current_tx.saturating_sub(self.last_tx_bytes)) as f64 / elapsed.as_secs_f64()) as u64
        } else {
            0
        };
        
        self.last_network_update = Instant::now();
        self.last_rx_bytes = current_rx;
        self.last_tx_bytes = current_tx;
        
        NetworkIo {
            rx_speed,
            tx_speed,
            is_docker_container: self.is_docker_container,
        }
    }

    pub fn get_processes(&self) -> Vec<ProcessInfo> {
        let mut processes: Vec<ProcessInfo> = self.system.processes()
            .iter()
            .map(|(pid, process)| ProcessInfo {
                pid: pid.as_u32(),
                name: process.name().to_string(),
                cpu_usage: process.cpu_usage(),
                memory: process.memory(),
            })
            .collect();
        
        processes.sort_by(|a, b| b.cpu_usage.partial_cmp(&a.cpu_usage).unwrap_or(std::cmp::Ordering::Equal));
        
        processes
    }

    pub fn kill_process(&mut self, pid: u32) -> KillResult {
        use sysinfo::Pid;
        
        let pid = Pid::from_u32(pid);
        
        if let Some(process) = self.system.process(pid) {
            if process.kill_with(sysinfo::Signal::Term) {
                self.system.refresh_processes();
                KillResult::Success
            } else {
                KillResult::Failed("Failed to send termination signal".to_string())
            }
        } else {
            KillResult::ProcessNotFound
        }
    }
}

impl Default for SystemMonitor {
    fn default() -> Self {
        Self::new()
    }
}
