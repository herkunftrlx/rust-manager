use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Cell, Gauge, Paragraph, Row, Sparkline, Table, TableState},
    Frame, Terminal,
};
use std::cmp::Reverse;
use std::error::Error;
use std::io;
use std::time::{Duration, Instant};
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, Pid, ProcessRefreshKind, RefreshKind, System};

#[derive(PartialEq, Clone, Copy)]
enum SortBy {
    Memory,
    Cpu,
    Pid,
    Name,
}

struct ProcessItem {
    pid: u32,
    name: String,
    memory: u64,
    cpu: f32,
}

struct App {
    system: System,
    table_state: TableState,
    processes: Vec<ProcessItem>,
    cpu_history: Vec<u64>,
    sort_by: SortBy,
    filter: String,
    is_filtering: bool,
    status_msg: Option<(String, Instant)>,
    selected_index: usize,
    should_quit: bool,
}

impl App {
    fn new() -> Result<Self, Box<dyn Error>> {
        let mut system = System::new_with_specifics(
            RefreshKind::nothing()
                .with_cpu(CpuRefreshKind::everything())
                .with_memory(MemoryRefreshKind::everything())
                .with_processes(ProcessRefreshKind::everything()),
        )?;

        system.refresh_cpu_all();
        system.refresh_all();

        let mut app = Self {
            system,
            table_state: TableState::default(),
            processes: Vec::new(),
            cpu_history: vec![0; 40],
            sort_by: SortBy::Memory,
            filter: String::new(),
            is_filtering: false,
            status_msg: None,
            selected_index: 0,
            should_quit: false,
        };

        app.refresh();
        if !app.processes.is_empty() {
            app.table_state.select(Some(0));
        }

        Ok(app)
    }

    fn refresh(&mut self) {
        self.system.refresh_cpu_all();
        self.system.refresh_all();

        // CPU geçmişini güncelle
        let global_cpu = self.system.global_cpu_usage().round() as u64;
        self.cpu_history.push(global_cpu);
        if self.cpu_history.len() > 40 {
            self.cpu_history.remove(0);
        }

        // Süreçleri topla ve filtrele
        let filter_lower = self.filter.to_lowercase();
        let mut list: Vec<ProcessItem> = self
            .system
            .processes()
            .iter()
            .filter_map(|(&pid, p)| {
                let name = p.name().to_string_lossy().to_string();
                if !filter_lower.is_empty() && !name.to_lowercase().contains(&filter_lower) {
                    return None;
                }
                Some(ProcessItem {
                    pid: pid.as_u32(),
                    name,
                    memory: p.memory(),
                    cpu: p.cpu_usage(),
                })
            })
            .collect();

        // Sırala
        match self.sort_by {
            SortBy::Memory => list.sort_by_key(|p| Reverse(p.memory)),
            SortBy::Cpu => list.sort_by(|a, b| b.cpu.partial_cmp(&a.cpu).unwrap_or(std::cmp::Ordering::Equal)),
            SortBy::Pid => list.sort_by_key(|p| p.pid),
            SortBy::Name => list.sort_by_key(|a| a.name.to_lowercase()),
        }

        self.processes = list;

        // Seçili satırı geçerli sınırlar içinde tut
        if self.processes.is_empty() {
            self.selected_index = 0;
            self.table_state.select(None);
        } else {
            if self.selected_index >= self.processes.len() {
                self.selected_index = self.processes.len().saturating_sub(1);
            }
            self.table_state.select(Some(self.selected_index));
        }
    }

    fn next(&mut self) {
        if self.processes.is_empty() {
            return;
        }
        if self.selected_index + 1 < self.processes.len() {
            self.selected_index += 1;
        } else {
            self.selected_index = 0;
        }
        self.table_state.select(Some(self.selected_index));
    }

    fn previous(&mut self) {
        if self.processes.is_empty() {
            return;
        }
        if self.selected_index > 0 {
            self.selected_index -= 1;
        } else {
            self.selected_index = self.processes.len().saturating_sub(1);
        }
        self.table_state.select(Some(self.selected_index));
    }

    fn kill_selected(&mut self) {
        if let Some(item) = self.processes.get(self.selected_index) {
            let pid = Pid::from_u32(item.pid);
            let name = item.name.clone();

            if let Some(process) = self.system.process(pid) {
                if process.kill() {
                    self.status_msg = Some((
                        format!("✓ Süreç sonlandırıldı: {} (PID: {})", name, pid),
                        Instant::now(),
                    ));
                } else {
                    self.status_msg = Some((
                        format!("✗ Süreç sonlandırılamadı: {} (PID: {}) — Erişim reddedildi mi?", name, pid),
                        Instant::now(),
                    ));
                }
            }
        }
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.0} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // Terminali ayarla
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let app = App::new();

    let res = match app {
        Ok(mut app) => run_app(&mut terminal, &mut app),
        Err(e) => Err(e),
    };

    // Terminali eski hâline döndür
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(err) = res {
        eprintln!("Uygulama Hatası: {err:?}");
    }

    Ok(())
}

fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App,
) -> Result<(), Box<dyn Error>> {
    let tick_rate = Duration::from_millis(800);
    let mut last_tick = Instant::now();

    loop {
        terminal.draw(|f| ui(f, app))?;

        let timeout = tick_rate.saturating_sub(last_tick.elapsed());
        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
                    if app.is_filtering {
                        match key.code {
                            KeyCode::Esc | KeyCode::Enter => {
                                app.is_filtering = false;
                            }
                            KeyCode::Backspace => {
                                app.filter.pop();
                                app.refresh();
                            }
                            KeyCode::Char(c) => {
                                app.filter.push(c);
                                app.refresh();
                            }
                            _ => {}
                        }
                    } else {
                        match key.code {
                            KeyCode::Char('q') | KeyCode::Esc => {
                                app.should_quit = true;
                            }
                            KeyCode::Down | KeyCode::Char('j') => {
                                app.next();
                            }
                            KeyCode::Up | KeyCode::Char('k') => {
                                app.previous();
                            }
                            KeyCode::Char('m') => {
                                app.sort_by = SortBy::Memory;
                                app.refresh();
                            }
                            KeyCode::Char('c') => {
                                app.sort_by = SortBy::Cpu;
                                app.refresh();
                            }
                            KeyCode::Char('p') => {
                                app.sort_by = SortBy::Pid;
                                app.refresh();
                            }
                            KeyCode::Char('n') => {
                                app.sort_by = SortBy::Name;
                                app.refresh();
                            }
                            KeyCode::Char('/') => {
                                app.is_filtering = true;
                            }
                            KeyCode::Char('K') | KeyCode::Delete => {
                                app.kill_selected();
                                app.refresh();
                            }
                            _ => {}
                        }
                    }
        }

        if last_tick.elapsed() >= tick_rate {
            app.refresh();
            last_tick = Instant::now();
        }

        if app.should_quit {
            break;
        }
    }

    Ok(())
}

fn ui(f: &mut Frame, app: &mut App) {
    let size = f.area();

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Başlık ve Sistem Bilgileri
            Constraint::Length(7), // Göstergeler ve Grafik (RAM ve CPU)
            Constraint::Min(8),    // Süreç Tablosu
            Constraint::Length(3), // Alt Bilgi ve Kısayollar
        ])
        .split(size);

    // 1. Başlık Bloğu
    let host_name = System::host_name().unwrap_or_else(|_| "Bilgisayar".into());
    let os_name = System::name().unwrap_or_else(|_| "Windows".into());
    let uptime = System::uptime().unwrap_or(0);
    let hours = uptime / 3600;
    let mins = (uptime % 3600) / 60;

    let header_text = vec![
        Span::styled("🦀 RUST-MANAGER ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw("— Windows 11 Saf Rust Görev Yöneticisi | Bilgisayar: "),
        Span::styled(host_name, Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw(format!(" ({os_name}) | Çalışma Süresi: {hours}sa {mins}dk")),
    ];
    let header = Paragraph::new(Line::from(header_text))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(header, chunks[0]);

    // 2. Ölçüm Bloğu (CPU ve RAM olarak ikiye bölünür)
    let metrics_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(50), Constraint::Percentage(50)])
        .split(chunks[1]);

    // 2a. CPU Bloğu
    let global_cpu = app.system.global_cpu_usage();
    let cpu_cores = app.system.cpus().len();
    let cpu_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(2)])
        .split(metrics_chunks[0]);

    let cpu_gauge = Gauge::default()
        .block(Block::default().title(format!(" CPU Kullanımı: {:.1}% ({} Çekirdek) ", global_cpu, cpu_cores)).borders(Borders::TOP | Borders::LEFT | Borders::RIGHT))
        .gauge_style(
            if global_cpu > 80.0 {
                Style::default().fg(Color::Red)
            } else if global_cpu > 50.0 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Cyan)
            },
        )
        .percent(global_cpu.clamp(0.0, 100.0) as u16);
    f.render_widget(cpu_gauge, cpu_chunks[0]);

    let sparkline = Sparkline::default()
        .block(Block::default().borders(Borders::BOTTOM | Borders::LEFT | Borders::RIGHT))
        .data(&app.cpu_history)
        .style(Style::default().fg(Color::Cyan));
    f.render_widget(sparkline, cpu_chunks[1]);

    // 2b. RAM Bloğu
    let total_mem = app.system.total_memory();
    let used_mem = app.system.used_memory();
    let mem_pct = if total_mem > 0 {
        ((used_mem as f64 / total_mem as f64) * 100.0).round() as u16
    } else {
        0
    };

    let ram_gauge = Gauge::default()
        .block(
            Block::default()
                .title(format!(
                    " Bellek: {} / {} ({mem_pct}%) ",
                    format_bytes(used_mem),
                    format_bytes(total_mem)
                ))
                .borders(Borders::ALL),
        )
        .gauge_style(
            if mem_pct > 85 {
                Style::default().fg(Color::Red)
            } else if mem_pct > 65 {
                Style::default().fg(Color::Yellow)
            } else {
                Style::default().fg(Color::Green)
            },
        )
        .percent(mem_pct);
    f.render_widget(ram_gauge, metrics_chunks[1]);

    // 3. Süreç Tablosu
    let sort_indicator = match app.sort_by {
        SortBy::Memory => "Sıralama: [M] Bellek ▼",
        SortBy::Cpu => "Sıralama: [C] CPU ▼",
        SortBy::Pid => "Sıralama: [P] PID ▲",
        SortBy::Name => "Sıralama: [N] Ad ▲",
    };

    let filter_text = if app.is_filtering {
        format!(" | Filtre: {}█ (Bitirmek için Enter)", app.filter)
    } else if !app.filter.is_empty() {
        format!(" | Filtre: '{}' (Düzenlemek için /)", app.filter)
    } else {
        "".to_string()
    };

    let table_title = format!(" Süreçler ({}) [{sort_indicator}{filter_text}] ", app.processes.len());

    let header_cells = ["PID", "Süreç Adı", "Bellek", "CPU %"]
        .iter()
        .map(|h| Cell::from(*h).style(Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)));
    let header_row = Row::new(header_cells).height(1).bottom_margin(1);

    let rows: Vec<Row> = app
        .processes
        .iter()
        .map(|item| {
            let mem_str = format_bytes(item.memory);
            let mem_color = if item.memory > 1024 * 1024 * 1024 {
                Color::Red
            } else if item.memory > 400 * 1024 * 1024 {
                Color::Yellow
            } else {
                Color::White
            };

            let cpu_color = if item.cpu > 20.0 {
                Color::Red
            } else if item.cpu > 5.0 {
                Color::Yellow
            } else {
                Color::White
            };

            Row::new(vec![
                Cell::from(item.pid.to_string()).style(Style::default().fg(Color::Cyan)),
                Cell::from(item.name.clone()).style(Style::default().fg(Color::White)),
                Cell::from(mem_str).style(Style::default().fg(mem_color)),
                Cell::from(format!("{:.1}%", item.cpu)).style(Style::default().fg(cpu_color)),
            ])
            .height(1)
        })
        .collect();

    let table = Table::new(
        rows,
        [
            Constraint::Length(10), // PID
            Constraint::Min(25),    // Ad
            Constraint::Length(16), // Bellek
            Constraint::Length(12), // CPU
        ],
    )
    .header(header_row)
    .block(
        Block::default()
            .borders(Borders::ALL)
            .title(table_title)
            .border_style(Style::default().fg(Color::DarkGray)),
    )
    .row_highlight_style(
        Style::default()
            .bg(Color::Rgb(40, 44, 52))
            .fg(Color::Cyan)
            .add_modifier(Modifier::BOLD),
    )
    .highlight_symbol("▶ ");

    f.render_stateful_widget(table, chunks[2], &mut app.table_state);

    // 4. Alt Bilgi ve Durum Satırı
    let status_line = if let Some((msg, created)) = &app.status_msg {
        if created.elapsed() < Duration::from_secs(4) {
            Line::from(vec![
                Span::styled("⚡ ", Style::default().fg(Color::Yellow)),
                Span::styled(msg.as_str(), Style::default().fg(Color::LightGreen).add_modifier(Modifier::BOLD)),
            ])
        } else {
            default_footer()
        }
    } else {
        default_footer()
    };

    let footer = Paragraph::new(status_line)
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::DarkGray)));
    f.render_widget(footer, chunks[3]);
}

fn default_footer() -> Line<'static> {
    Line::from(vec![
        Span::styled("[q]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" Çıkış  "),
        Span::styled("[↑/↓ j/k]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" Gezin  "),
        Span::styled("[m]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" Bellek Sırala  "),
        Span::styled("[c]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" CPU Sırala  "),
        Span::styled("[/]", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" Filtrele  "),
        Span::styled("[Shift+K/Del]", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
        Span::raw(" Süreci Sonlandır"),
    ])
}
