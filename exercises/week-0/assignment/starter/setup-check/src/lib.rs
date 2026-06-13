//! Week 0 — verify toolchain before the cohort starts.

use std::process::Command;

pub fn rustc_version() -> Result<String, String> {
    let output = Command::new("rustc")
        .arg("--version")
        .output()
        .map_err(|e| format!("rustc not found: {e}"))?;
    if !output.status.success() {
        return Err("rustc --version failed".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

pub fn cargo_version() -> Result<String, String> {
    let output = Command::new("cargo")
        .arg("--version")
        .output()
        .map_err(|e| format!("cargo not found: {e}"))?;
    if !output.status.success() {
        return Err("cargo --version failed".into());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}
