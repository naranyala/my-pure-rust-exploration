// c2r.rs — Pure Rust, zero dependencies, single-header C → Rust FFI generator
// Compile: rustc c2r.rs -o c2r
// Usage:   ./c2r stb_image.h stb_image > lib.rs

use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 3 {
        eprintln!("Usage: {} <header.h> <crate-name>", args[0]);
        std::process::exit(1);
    }

    let path = &args[1];
    let crate_name = &args[2];

    let file = File::open(path).unwrap_or_else(|e| {
        eprintln!("Cannot open {}: {}", path, e);
        std::process::exit(1);
    });

    let mut out = std::io::stdout();
    writeln!(out, "// Auto-generated Rust bindings for {crate_name}").unwrap();
    writeln!(out, "#[link(name = \"{crate_name}\")]").unwrap();
    writeln!(out, "extern \"C\" {{").unwrap();

    let reader = BufReader::new(file);
    let mut in_comment = false;

    for line_res in reader.lines() {
        let line = line_res.unwrap();
        let trimmed = line.trim_end();

        // Skip empty lines and obvious non-declarations
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            continue;
        }

        // Very small comment skipper
        if trimmed.contains("/*") {
            in_comment = true;
        }
        if in_comment {
            if trimmed.contains("*/") {
                in_comment = false;
            }
            continue;
        }

        // Strip common single-header API macros
        let mut decl = trimmed;
        for &prefix in &[
            "API ",
            "MA_API ",
            "CGLTF_API ",
            "STBIRDEF ",
            "GLFWAPI ",
            "extern ",
        ] {
            if decl.starts_with(prefix) {
                decl = decl[prefix.len()..].trim_start();
            }
        }

        // Look for function declarations ending with ';'
        if decl.contains('(') && decl.contains(')') && decl.ends_with(';') {
            let decl_no_semi = &decl[..decl.len() - 1];
            if let Some((ret_and_name, param_part)) = decl_no_semi.rsplit_once(' ') {
                if param_part.contains('(') {
                    if let Some(open_paren) = param_part.find('(') {
                        let name = &param_part[..open_paren];
                        let params_str = &param_part[open_paren + 1..].trim_end_matches(')');

                        write!(out, "    pub fn {}(", name).unwrap();

                        let mut first = true;
                        if !params_str.is_empty() && params_str != "void" {
                            for raw_param in params_str.split(',') {
                                let param = raw_param.trim();
                                if param == "..." {
                                    if !first {
                                        write!(out, ", ").unwrap();
                                    }
                                    write!(out, "...").unwrap();
                                    first = false;
                                    continue;
                                }

                                let (rust_ty, param_name) = parse_param(param);
                                if !first {
                                    write!(out, ", ").unwrap();
                                }
                                write!(out, "{}: {}", param_name, rust_ty).unwrap();
                                first = false;
                            }
                        }

                        let ret_ty = c_to_rust_type(ret_and_name.trim(), 0);
                        if ret_ty != "()".to_string() {
                            write!(out, ") -> {ret_ty}").unwrap();
                        } else {
                            write!(out, ")").unwrap();
                        }
                        writeln!(out, ";").unwrap();
                    }
                }
            }
        }
    }

    writeln!(out, "}}").unwrap();
    writeln!(out, "\n// Add to build.rs: cc::Build::new().file(\"{crate_name}.c\").compile(\"{crate_name}\");").unwrap();
}

// ---------------------------------------------------------------------
// Helper: turn C parameter like "const char *path" → ("*const i8", "path")
fn parse_param(param: &str) -> (String, String) {
    let mut parts: Vec<&str> = param.split_whitespace().collect();
    if parts.is_empty() {
        return ("std::ffi::c_void".to_string(), "arg".to_string());
    }

    let mut ptr_count = 0usize;
    while parts.last().map_or(false, |s| s.ends_with('*')) {
        let last = parts.pop().unwrap();
        ptr_count += last.chars().filter(|&c| c == '*').count();
    }

    let name = if !parts.is_empty() && !parts[parts.len() - 1].ends_with('*') {
        parts.pop().unwrap()
    } else {
        "arg"
    };

    let type_str = parts.join(" ");
    let rust_ty = c_to_rust_type(&type_str, ptr_count);
    (rust_ty, name.to_string())
}

// ---------------------------------------------------------------------
// Core type mapping
fn c_to_rust_type(c_ty: &str, extra_ptrs: usize) -> String {
    let base = c_ty.trim();
    let mut ty = match base {
        "" | "void" => return "()".to_string(),
        "char" | "signed char" => "i8".to_string(),
        "unsigned char" => "u8".to_string(),
        "short" | "signed short" => "i16".to_string(),
        "unsigned short" => "u16".to_string(),
        "int" | "signed int" => "i32".to_string(),
        "unsigned int" | "uint32_t" => "u32".to_string(),
        "long" | "long int" => "i64".to_string(),
        "unsigned long" | "uint64_t" => "u64".to_string(),
        "long long" => "i64".to_string(),
        "unsigned long long" => "u64".to_string(),
        "float" => "f32".to_string(),
        "double" => "f64".to_string(),
        "size_t" => "usize".to_string(),
        "bool" | "_Bool" => "bool".to_string(),
        // Common single-header opaque structs / typedefs
        _ if base.contains("stb_")
            || base.contains("ma_")
            || base.contains("cgltf_")
            || base.ends_with("_t") =>
        {
            base.to_string()
        }
        // Fallback: treat as opaque pointer
        _ => format!("{base}_t"),
    };

    // Apply pointer levels
    let mut total_ptrs = extra_ptrs;
    if base.contains('*') {
        total_ptrs += base.chars().filter(|&c| c == '*').count();
    }

    for _ in 0..total_ptrs {
        ty = if ty == "i8" || ty == "u8" || ty.contains("char") || ty.contains("const") {
            format!("*const {ty}")
        } else {
            format!("*mut {ty}")
        };
    }

    ty
}
