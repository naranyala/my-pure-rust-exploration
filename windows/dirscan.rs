use std::env;
use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;
use std::ptr;

#[repr(C)]
struct ULARGE_INTEGER {
    quad_part: u64,
}

#[link(name = "kernel32")]
extern "system" {
    fn GetDiskFreeSpaceExW(
        lpDirectoryName: *const u16,
        lpFreeBytesAvailableToCaller: *mut ULARGE_INTEGER,
        lpTotalNumberOfBytes: *mut ULARGE_INTEGER,
        lpTotalNumberOfFreeBytes: *mut ULARGE_INTEGER,
    ) -> i32;

    fn GetLastError() -> u32;
}

fn to_wide_string(s: &str) -> Vec<u16> {
    OsStr::new(s)
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

fn main() {
    // Default drive C:\ unless user passes one arg
    let args: Vec<String> = env::args().collect();
    let drive_str = if args.len() > 1 { &args[1] } else { "C:\\" };

    let drive_wide = to_wide_string(drive_str);

    let mut free_avail = ULARGE_INTEGER { quad_part: 0 };
    let mut total_bytes = ULARGE_INTEGER { quad_part: 0 };
    let mut total_free = ULARGE_INTEGER { quad_part: 0 };

    let result = unsafe {
        GetDiskFreeSpaceExW(
            drive_wide.as_ptr(),
            &mut free_avail,
            &mut total_bytes,
            &mut total_free,
        )
    };

    if result == 0 {
        let error = unsafe { GetLastError() };
        eprintln!("Failed to query disk: {}", error);
        return;
    }

    println!("Drive: {}", drive_str);
    println!("  Total:        {} MB", total_bytes.quad_part / 1024 / 1024);
    println!("  Free:         {} MB", total_free.quad_part / 1024 / 1024);
    println!("  Free (user):  {} MB", free_avail.quad_part / 1024 / 1024);
}
