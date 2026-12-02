//! The runtime library the tests load, found once for every test that
//! needs one: `XMIP_RUNTIME_LIBRARY` where it names a file — the variable the
//! .NET surfaces' one rule reads too (ADR-0052) — else xmip-core-operate's
//! library where cargo built it in this build directory, found above the
//! test program (`file::built`, the estate's one rule).
//! Absent when neither is there, which the asking test says and skips.

use std::env::consts::{DLL_PREFIX, DLL_SUFFIX};
use std::path::PathBuf;

/// The variable naming the runtime library.
const VARIABLE: &str = "XMIP_RUNTIME_LIBRARY";

/// The runtime library to test against, if one is built.
pub fn runtime_library() -> Option<PathBuf> {
    let named = std::env::var_os(VARIABLE).map(PathBuf::from);
    let name = format!("{DLL_PREFIX}xmip_core_operate{DLL_SUFFIX}");
    let path = named
        .filter(|path| path.is_file())
        .or_else(|| file::built::found(&name))
        .unwrap_or_else(|| PathBuf::from(&name));

    if path.is_file() {
        Some(path)
    } else {
        println!(
            "skipped: no runtime library at {} and no {VARIABLE}",
            path.display()
        );
        None
    }
}
