# GitHub Hosts Switcher

A Rust tool to automatically fetch GitHub hosts from the internet and update your macOS `/etc/hosts` file.

## Features

- Fetches latest GitHub hosts from `https://raw.hellogithub.com/hosts` (Official Mirror).
- Safely updates `/etc/hosts` by managing a dedicated block.
- Preserves your existing hosts configuration.
- **Enhanced DNS Flush**: aggressively flushes macOS DNS cache (`mDNSResponder` and `dscacheutil`).
- **Connectivity Check**: Automatically pings `github.com` to verify the fix.

## Usage

### Build

```bash
cargo build --release
```

### Run

Since this tool modifies `/etc/hosts`, it requires root permissions.

```bash
sudo ./target/release/github-hosts-switcher
```

## Troubleshooting

If GitHub is still not accessible after running the tool:

1.  **Check the Output**: Look for "Connectivity verified: github.com is reachable!".
    - If you see this message, the hosts file works, and the issue is likely **Browser Cache** or **Proxy Settings**.
    - If you see "Could not ping github.com", the IPs might be blocked in your network environment.

2.  **Browser Cache**:
    - Chrome: Go to `chrome://net-internals/#dns` and click "Clear host cache".
    - Safari: Enable Develop menu -> Empty Caches.
    - Or simply restart your browser.

3.  **Proxy/VPN**:
    - If you use tools like ClashX, Surge, or VPNs, they might override the system DNS or `/etc/hosts`. Try turning them off or checking their "Enhanced Mode" / "TUN Mode" settings.
