use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use chrono::Local;

const HOSTS_URL: &str = "https://raw.hellogithub.com/hosts";
const HOSTS_FILE: &str = "/etc/hosts";
const START_MARKER: &str = "# BEGIN GITHUB HOSTS (Managed by github-hosts-switcher)";
const END_MARKER: &str = "# END GITHUB HOSTS";

fn main() -> Result<()> {
    println!("Starting GitHub Hosts Switcher...");

    // 1. Fetch hosts from remote
    println!("Fetching hosts from {}...", HOSTS_URL);
    let fetched_hosts = fetch_hosts().context("Failed to fetch hosts")?;
    println!("Fetched {} bytes of data.", fetched_hosts.len());

    // 2. Prepare the new block content
    let update_time = Local::now().format("%Y-%m-%d %H:%M:%S");
    let new_block = format!(
        "{}\n# Updated at: {}\n{}\n{}",
        START_MARKER, update_time, fetched_hosts.trim(), END_MARKER
    );

    // 3. Read current hosts file
    let hosts_path = Path::new(HOSTS_FILE);
    let current_content = fs::read_to_string(hosts_path)
        .context(format!("Failed to read {}", HOSTS_FILE))?;

    // 4. Merge content
    let final_content = merge_hosts(&current_content, &new_block);

    // 5. Write back to hosts file
    // Note: This requires root permissions usually
    println!("Writing to {}...", HOSTS_FILE);
    fs::write(hosts_path, final_content).context(format!(
        "Failed to write to {}. Please run with sudo.",
        HOSTS_FILE
    ))?;

    println!("Successfully updated hosts file!");
    
    // 6. Optional: Flush DNS cache on macOS
    if cfg!(target_os = "macos") {
        println!("Attempting to flush DNS cache...");
        
        // Method 1: killall -HUP mDNSResponder
        let status1 = std::process::Command::new("killall")
            .arg("-HUP")
            .arg("mDNSResponder")
            .status();
            
        // Method 2: dscacheutil -flushcache
        let status2 = std::process::Command::new("dscacheutil")
            .arg("-flushcache")
            .status();
            
        if status1.is_ok() || status2.is_ok() {
            println!("DNS cache flushed successfully.");
        } else {
            println!("Warning: Failed to flush DNS cache. You might need to do it manually.");
        }
    }

    // 7. Verify connectivity
    println!("Verifying connectivity to github.com...");
    // We use a simple ping or just resolve checking. 
    // Since we are root, we can try to ping.
    let ping_status = std::process::Command::new("ping")
        .arg("-c")
        .arg("3")
        .arg("github.com")
        .status();

    if let Ok(status) = ping_status {
        if status.success() {
            println!("Connectivity verified: github.com is reachable!");
        } else {
            println!("Warning: Could not ping github.com. Please check your network or firewall.");
        }
    } else {
        println!("Skipping ping check (ping command not found).");
    }

    Ok(())
}

fn fetch_hosts() -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .user_agent("github-hosts-switcher/0.1.0")
        .build()?;
    let body = client.get(HOSTS_URL).send()?.text()?;
    Ok(body)
}

fn merge_hosts(current: &str, new_block: &str) -> String {
    if let Some(start_idx) = current.find(START_MARKER) {
        if let Some(end_idx) = current.find(END_MARKER) {
            // Block exists, replace it
            let before = &current[..start_idx];
            let after_marker_start = end_idx + END_MARKER.len();
            let after = if after_marker_start < current.len() {
                &current[after_marker_start..]
            } else {
                ""
            };
            
            // Clean up potential newlines around the replaced block to avoid growing gaps
            let before_trimmed = before.trim_end();
            let after_trimmed = after.trim_start();
            
            return format!("{}\n\n{}\n\n{}", before_trimmed, new_block, after_trimmed);
        }
    }
    
    // Block does not exist, append it
    format!("{}\n\n{}", current.trim_end(), new_block)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merge_hosts_new() {
        let current = "127.0.0.1 localhost";
        let new_block = "# BEGIN\n1.2.3.4 github.com\n# END";
        let result = merge_hosts(current, new_block);
        assert!(result.contains(current));
        assert!(result.contains(new_block));
    }

    #[test]
    fn test_merge_hosts_replace() {
        let current = "127.0.0.1 localhost\n\n# BEGIN GITHUB HOSTS (Managed by github-hosts-switcher)\nold data\n# END GITHUB HOSTS\n\n::1 localhost";
        let new_block = "# BEGIN GITHUB HOSTS (Managed by github-hosts-switcher)\nnew data\n# END GITHUB HOSTS";
        let result = merge_hosts(current, new_block);
        assert!(result.contains("127.0.0.1 localhost"));
        assert!(result.contains("::1 localhost"));
        assert!(result.contains("new data"));
        assert!(!result.contains("old data"));
    }
}
