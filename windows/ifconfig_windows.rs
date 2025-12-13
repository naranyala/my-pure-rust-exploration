#![windows_subsystem = "console"]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::{ffi::CStr, ptr::null_mut};

#[repr(C)]
struct SOCKADDR {
    family: u16,
    data: [u8; 14],
}

#[repr(C)]
struct SOCKET_ADDRESS {
    lpSockaddr: *mut SOCKADDR,
    iSockaddrLength: i32,
}

#[repr(C)]
struct IP_ADAPTER_UNICAST_ADDRESS_LH {
    Length: u32,
    Flags: u32,
    Next: *mut Self,
    Address: SOCKET_ADDRESS,
    PrefixOrigin: i32,
    SuffixOrigin: i32,
    DadState: i32,
    ValidLifetime: u32,
    PreferredLifetime: u32,
    LeaseLifetime: u32,
    OnLinkPrefixLength: u8,
}

#[repr(C)]
struct IP_ADAPTER_ADDRESSES_LH {
    Length: u32,
    IfIndex: u32,
    Next: *mut Self,
    AdapterName: *mut u8,
    FirstUnicastAddress: *mut IP_ADAPTER_UNICAST_ADDRESS_LH,
    FirstAnycastAddress: *mut u8,
    FirstMulticastAddress: *mut u8,
    FirstDnsServerAddress: *mut u8,
    DnsSuffix: *mut u16,
    Description: *mut u16,
    FriendlyName: *mut u16,
    PhysicalAddress: [u8; 8],
    PhysicalAddressLength: u32,
    Flags: u32,
    Mtu: u32,
    IfType: u32,
    OperStatus: u32,
    Ipv6IfIndex: u32,
    ZoneIndices: [u32; 16],
    FirstPrefix: *mut u8,
}

type ULONG = u32;
const AF_UNSPEC: u16 = 0;
const GAA_FLAG_NONE: ULONG = 0;
const ERROR_BUFFER_OVERFLOW: ULONG = 111;
const IF_OPER_STATUS_UP: u32 = 1;

#[link(name = "iphlpapi")]
extern "system" {
    fn GetAdaptersAddresses(
        Family: u16,
        Flags: ULONG,
        Reserved: *mut u8,
        AdapterAddresses: *mut IP_ADAPTER_ADDRESSES_LH,
        SizePointer: *mut ULONG,
    ) -> ULONG;
}

#[link(name = "ws2_32")]
extern "system" {
    fn WSAAddressToStringA(
        addr: *mut SOCKADDR,
        addr_len: u32,
        _p: *mut u8,
        buf: *mut u8,
        buflen: *mut u32,
    ) -> i32;
}

fn wide_to_utf8(w: *mut u16) -> String {
    unsafe {
        if w.is_null() {
            return String::new();
        }
        let mut len = 0;
        while *w.add(len) != 0 {
            len += 1;
        }
        String::from_utf16_lossy(std::slice::from_raw_parts(w, len))
    }
}

fn main() {
    unsafe {
        let mut buf_len: ULONG = 15_000;
        let mut buf: Vec<u8> = vec![0; buf_len as usize];

        let mut ret = GetAdaptersAddresses(
            AF_UNSPEC,
            GAA_FLAG_NONE,
            null_mut(),
            buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
            &mut buf_len,
        );

        if ret == ERROR_BUFFER_OVERFLOW {
            buf.resize(buf_len as usize, 0);
            ret = GetAdaptersAddresses(
                AF_UNSPEC,
                GAA_FLAG_NONE,
                null_mut(),
                buf.as_mut_ptr() as *mut IP_ADAPTER_ADDRESSES_LH,
                &mut buf_len,
            );
        }

        if ret != 0 {
            eprintln!("GetAdaptersAddresses failed: {}", ret);
            return;
        }

        let mut cur = buf.as_ptr() as *const IP_ADAPTER_ADDRESSES_LH;

        while !cur.is_null() {
            println!("=== Interface ===");
            println!("Name: {}", wide_to_utf8((*cur).FriendlyName));
            println!("Description: {}", wide_to_utf8((*cur).Description));

            let mac_len = (*cur).PhysicalAddressLength as usize;
            if mac_len > 0 {
                print!("MAC Address: ");
                for i in 0..mac_len {
                    print!(
                        "{:02X}{}",
                        (*cur).PhysicalAddress[i],
                        if i + 1 == mac_len { "\n" } else { ":" }
                    );
                }
            } else {
                println!("MAC Address: N/A");
            }

            let status = if (*cur).OperStatus == IF_OPER_STATUS_UP {
                "UP"
            } else {
                "DOWN"
            };
            println!("Status: {}", status);

            let mut ipv6_addrs = Vec::new();
            let mut ipv4_addrs = Vec::new();

            let mut uni = (*cur).FirstUnicastAddress;
            while !uni.is_null() {
                let sa = (*uni).Address.lpSockaddr;
                let mut ip_buf = [0u8; 256];
                let mut ip_len = 256u32;

                if WSAAddressToStringA(
                    sa,
                    (*uni).Address.iSockaddrLength as u32,
                    null_mut(),
                    ip_buf.as_mut_ptr(),
                    &mut ip_len,
                ) == 0
                {
                    let ip = CStr::from_ptr(ip_buf.as_ptr() as *const i8)
                        .to_string_lossy()
                        .to_string();
                    if (*sa).family == 2 {
                        ipv4_addrs.push(ip);
                    } else {
                        ipv6_addrs.push(ip);
                    }
                }
                uni = (*uni).Next;
            }

            for ip in ipv6_addrs {
                println!("IPv6 Address: {}", ip);
            }
            for ip in ipv4_addrs {
                println!("IPv4 Address: {}", ip);
            }

            cur = (*cur).Next;
        }
    }
}
