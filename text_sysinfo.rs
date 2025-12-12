// src/main.rs
use std::io::{self, Write};
use std::thread;
use std::time::Duration;
use sysinfo::{CpuExt, System, SystemExt};

fn main() {
    let mut sys = System::new_all();
    let interval = Duration::from_millis(1000);

    loop {
        sys.refresh_all();

        let cpu = sys.global_cpu_info().cpu_usage().round() as u8;
        let mem_used = sys.used_memory() / 1024 / 1024;
        let mem_total = sys.total_memory() / 1024 / 1024;

        // Progress bars (10 chars)
        let cpu_bar = "█".repeat((cpu / 10) as usize) + &"░".repeat(10 - (cpu / 10) as usize);

        let line = format!(
            "CPU {cpu_bar} {cpu:3}%  MEM {mem_used:4}/{mem_total}GB  {temp}°C  ↓{down} ↑{up}  {extra}"
            // you can add GPU, battery, net speed, weather, etc here
        );

        print!("{}\r", line);
        io::stdout().flush().unwrap();

        thread::sleep(interval);
    }
}
