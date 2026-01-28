use crate::types::{SystemMetrics, Temperature};
use sysinfo::{Components, Disks, System};

pub struct SystemCollector {
    sys: System,
    components: Components,
    disks: Disks,
}

impl SystemCollector {
    pub fn new() -> Self {
        let mut sys = System::new_all();
        sys.refresh_all();
        
        Self {
            sys,
            components: Components::new_with_refreshed_list(),
            disks: Disks::new_with_refreshed_list(),
        }
    }

    pub fn collect(&mut self) -> SystemMetrics {
        // Refresh all metrics
        self.sys.refresh_all();
        self.components.refresh();
        self.disks.refresh();

        // CPU
        let cpu_usage = self.sys.global_cpu_info().cpu_usage();
        let cpu_count = self.sys.cpus().len();

        // Memory
        let memory_total = self.sys.total_memory();
        let memory_used = self.sys.used_memory();
        let memory_percent = if memory_total > 0 {
            (memory_used as f32 / memory_total as f32) * 100.0
        } else {
            0.0
        };

        // Disk (aggregate all disks)
        let (disk_used, disk_total) = self.disks.iter().fold((0u64, 0u64), |acc, disk| {
            (
                acc.0 + (disk.total_space() - disk.available_space()),
                acc.1 + disk.total_space(),
            )
        });
        let disk_percent = if disk_total > 0 {
            (disk_used as f32 / disk_total as f32) * 100.0
        } else {
            0.0
        };

        // Load average
        let load = System::load_average();
        let load_avg = [load.one, load.five, load.fifteen];

        // Uptime
        let uptime_secs = System::uptime();

        // Temperatures
        let temperatures: Vec<Temperature> = self
            .components
            .iter()
            .filter_map(|c| {
                let temp = c.temperature();
                if temp > 0.0 {
                    Some(Temperature {
                        label: c.label().to_string(),
                        celsius: temp,
                    })
                } else {
                    None
                }
            })
            .collect();

        let temperatures = if temperatures.is_empty() {
            None
        } else {
            Some(temperatures)
        };

        SystemMetrics {
            cpu_usage,
            cpu_count,
            memory_used,
            memory_total,
            memory_percent,
            disk_used,
            disk_total,
            disk_percent,
            load_avg,
            uptime_secs,
            temperatures,
        }
    }
}

impl Default for SystemCollector {
    fn default() -> Self {
        Self::new()
    }
}
