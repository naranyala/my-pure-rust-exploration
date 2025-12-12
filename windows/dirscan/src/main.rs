//! Windows storage scanner – Rust edition
//! cargo run

use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::Storage::FileSystem::{
    FindFirstVolumeW, FindNextVolumeW, FindVolumeClose, GetDiskFreeSpaceExW, GetVolumeInformationW,
    GetVolumePathNamesForVolumeNameW,
};

/// Format bytes into human-readable string (B, KiB, MiB, GiB, TiB)
fn pretty_bytes(mut n: u64) -> String {
    const UNITS: &[&str] = &["B", "KiB", "MiB", "GiB", "TiB"];
    let mut unit_idx = 0;
    let mut frac = 0.0;
    while n >= 1024 && unit_idx < UNITS.len() - 1 {
        frac = (n % 1024) as f64 / 1024.0;
        n /= 1024;
        unit_idx += 1;
    }
    format!("{:.2} {}", n as f64 + frac, UNITS[unit_idx])
}

/// True if the volume is a fixed disk (ignore CD-ROM, USB, network, etc.)
fn is_fixed_disk(volume_name: &[u16]) -> bool {
    unsafe {
        let mut flags = 0;
        let mut _dummy = 0u32;
        GetVolumeInformationW(
            windows::core::PCWSTR(volume_name.as_ptr()),
            None,
            None,
            None,
            &mut _dummy,
            &mut flags,
            None,
        )
        .ok()
        .map_or(false, |_| (flags & 0x00000008) != 0) // FILE_READ_ONLY_VOLUME
    }
}

fn main() {
    unsafe {
        let mut guid_buf = [0u16; 50];
        let handle = FindFirstVolumeW(&mut guid_buf).unwrap_or(INVALID_HANDLE_VALUE);
        if handle == INVALID_HANDLE_VALUE {
            eprintln!("No volumes found.");
            return;
        }

        println!("Windows Storage Scanner\n-----------------------");

        loop {
            // Convert \\?\Volume{...}\  to a DOS path like C:\
            let mut path_buf = [0u16; 260];
            let mut path_len = path_buf.len() as u32;
            GetVolumePathNamesForVolumeNameW(
                windows::core::PCWSTR(guid_buf.as_ptr()),
                &mut path_buf,
                &mut path_len,
            )
            .ok();

            let path_os = OsString::from_wide(&path_buf[..path_len as usize - 1]);
            let path_str = path_os.to_string_lossy().into_owned();

            if is_fixed_disk(&guid_buf) && !path_str.is_empty() {
                let mut free = 0u64;
                let mut total = 0u64;
                let mut dummy = 0u64;
                GetDiskFreeSpaceExW(
                    windows::core::PCWSTR(path_buf.as_ptr()),
                    Some(&mut dummy),
                    Some(&mut total),
                    Some(&mut free),
                )
                .ok();

                let used = total - free;
                println!(
                    "{:<4} total={:<10} free={:<10} used={:<10}",
                    path_str,
                    pretty_bytes(total),
                    pretty_bytes(free),
                    pretty_bytes(used)
                );
            }

            // Advance to next volume
            if FindNextVolumeW(handle, &mut guid_buf).is_err() {
                break;
            }
        }

        FindVolumeClose(handle);
    }
}
