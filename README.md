# 🦀 crab-top

> A blazing-fast, interactive, pure-Rust Task Manager & Process Monitor for Windows 11.  
> Zero C++ footguns. Zero memory leaks. Zero runtime lag.

---

## ⚡ Features

- 📊 **Real-time Gauges:** Visual CPU and RAM usage gauges with dynamic color indicators.
- 📈 **CPU History Sparkline:** Live moving graph of global processor load.
- 📋 **Interactive Process Table:**
  - Navigate seamlessly with `↑` / `↓` or Vim keys (`j` / `k`).
  - Sort on the fly by **Memory (`m`)**, **CPU (`c`)**, **PID (`p`)**, or **Name (`n`)**.
  - Search & filter processes instantly with `/`.
  - Terminate runaway or frozen processes with `Shift+K` or `Del`.
- 🛡️ **Memory-Safe:** 100% safe Rust, 0 `unsafe` blocks, bounds-checked system telemetry.
- 🪶 **Ultra Lightweight:** Uses ~2 MB RAM and 0% idle CPU while idling.

---

## ⌨️ Keybindings

| Key | Action |
| :--- | :--- |
| `↑` / `k` | Move selection up |
| `↓` / `j` | Move selection down |
| `m` | Sort by **Memory** (descending) |
| `c` | Sort by **CPU Usage** (descending) |
| `p` | Sort by **PID** |
| `n` | Sort alphabetically by **Name** |
| `/` | Filter processes (type name, `Enter` to confirm, `Esc` to cancel) |
| `Shift + K` / `Del` | Kill selected process |
| `q` / `Esc` | Quit application |

---

## 🚀 Installation & Running

### Prerequisites
Make sure you have [Rust & Cargo](https://rustup.rs/) installed.

### Run directly:
```powershell
git clone https://github.com/your-username/crab-top.git
cd crab-top
cargo run --release
```

### Install globally on Windows:
```powershell
cargo install --path .
```
Now you can launch it from any terminal by simply typing:
```powershell
crab-top
```

---

## 🏗️ Architecture & Stack

- **[ratatui](https://github.com/ratatui/ratatui)** — Modern terminal UI rendering with double-buffered frame diffing.
- **[crossterm](https://github.com/crossterm-rs/crossterm)** — Direct Windows console input and raw mode handling.
- **[sysinfo](https://github.com/GuillaumeGomez/sysinfo)** — Native Windows NT / Win32 process and hardware telemetry.

---

## 📄 License

MIT License. Designed with 🦀 and ☕ by Deniz.
