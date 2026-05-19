use ratatui::{
    backend::Backend,
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Style, Modifier},
    widgets::{Block, Borders, Gauge, Paragraph, Wrap, Sparkline, Dataset, Row, Table, TableState},
    Frame,
};
use crate::config::Config;
use crate::system::{CpuCore, MemoryInfo, DiskIo, NetworkIo, ProcessInfo};

pub struct AppData {
    pub cpu_cores: Vec<CpuCore>,
    pub cpu_avg: f32,
    pub memory: MemoryInfo,
    pub disk_io: DiskIo,
    pub network_io: NetworkIo,
    pub cpu_history: Vec<f64>,
    pub processes: Vec<ProcessInfo>,
    pub selected_process: usize,
    pub operation_log: Option<(String, bool)>,
}

#[derive(Debug, Clone)]
pub enum AppMessage {
    KillSelected,
    MoveUp,
    MoveDown,
}

impl AppData {
    pub fn new() -> Self {
        Self {
            cpu_cores: Vec::new(),
            cpu_avg: 0.0,
            memory: MemoryInfo {
                total: 0,
                used: 0,
                free: 0,
                percent: 0.0,
            },
            disk_io: DiskIo {
                read_speed: 0,
                write_speed: 0,
            },
            network_io: NetworkIo {
                rx_speed: 0,
                tx_speed: 0,
                is_docker_container: false,
            },
            cpu_history: Vec::new(),
            processes: Vec::new(),
            selected_process: 0,
            operation_log: None,
        }
    }

    pub fn update_cpu_history(&mut self, value: f32) {
        self.cpu_history.push(value as f64);
        if self.cpu_history.len() > 100 {
            self.cpu_history.remove(0);
        }
    }
}

impl Default for AppData {
    fn default() -> Self {
        Self::new()
    }
}

pub fn draw<B: Backend>(f: &mut Frame<B>, data: &AppData, config: &Config) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints(
            [
                Constraint::Length(3),
                Constraint::Min(8),
                Constraint::Length(8),
                Constraint::Length(5),
                Constraint::Length(5),
                Constraint::Min(6),
                Constraint::Length(3),
            ]
            .as_ref(),
        )
        .split(f.size());

    draw_header(f, chunks[0], config);
    draw_cpu_cores(f, chunks[1], data, config);
    draw_memory(f, chunks[2], data, config);
    draw_disk_io(f, chunks[3], data, config);
    draw_network_io(f, chunks[4], data, config);
    draw_process_list(f, chunks[5], data, config);
    draw_operation_log(f, chunks[6], data, config);
}

fn draw_header<B: Backend>(f: &mut Frame<B>, area: Rect, config: &Config) {
    let title = Paragraph::new("System Monitor TUI")
        .style(config.theme.highlight_style().add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(config.theme.border_style()),
        );
    f.render_widget(title, area);
}

fn draw_cpu_cores<B: Backend>(f: &mut Frame<B>, area: Rect, data: &AppData, config: &Config) {
    let cpu_block = Block::default()
        .title(" CPU Usage ")
        .borders(Borders::ALL)
        .border_style(config.theme.border_style());

    let inner_area = cpu_block.inner(area);
    f.render_widget(cpu_block, area);

    let core_count = data.cpu_cores.len();
    if core_count == 0 {
        return;
    }

    let available_height = inner_area.height as usize;
    let min_row_height = 3;
    let max_possible_rows = available_height / min_row_height;
    
    let mut cols = 1;
    let mut rows = core_count;
    
    while rows > max_possible_rows && cols < 8 {
        cols *= 2;
        rows = (core_count + cols - 1) / cols;
    }
    
    rows = rows.min(max_possible_rows);
    
    if rows == 0 {
        rows = 1;
        cols = core_count;
    }

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(vec![Constraint::Min(2); rows])
        .split(inner_area);

    for (i, row_chunk) in chunks.iter().enumerate() {
        let row_cores: Vec<&CpuCore> = data.cpu_cores
            .iter()
            .skip(i * cols)
            .take(cols)
            .collect();

        if row_cores.is_empty() {
            continue;
        }

        let actual_cols = row_cores.len();
        let col_chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints(vec![Constraint::Ratio(1, actual_cols as u32); actual_cols])
            .split(*row_chunk);

        for (j, core) in row_cores.iter().enumerate() {
            let gauge = Gauge::default()
                .block(Block::default().title(core.name.as_str()))
                .gauge_style(config.theme.cpu_style())
                .percent(core.usage as u16);
            f.render_widget(gauge, col_chunks[j]);
        }
    }
}

fn draw_memory<B: Backend>(f: &mut Frame<B>, area: Rect, data: &AppData, config: &Config) {
    let mem_block = Block::default()
        .title(" Memory ")
        .borders(Borders::ALL)
        .border_style(config.theme.border_style());

    let inner_area = mem_block.inner(area);
    f.render_widget(mem_block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)].as_ref())
        .split(inner_area);

    let total_gb = bytes_to_gb(data.memory.total);
    let used_gb = bytes_to_gb(data.memory.used);
    let label = format!("{:.2} / {:.2} GB ({:.1}%)", used_gb, total_gb, data.memory.percent);

    let gauge = Gauge::default()
        .block(Block::default().title(" RAM Usage "))
        .gauge_style(config.theme.memory_style())
        .percent(data.memory.percent as u16)
        .label(label);
    f.render_widget(gauge, chunks[0]);

    let sparkline = Sparkline::default()
        .block(Block::default().title(" CPU History "))
        .data(&data.cpu_history)
        .style(config.theme.cpu_style());
    f.render_widget(sparkline, chunks[1]);
}

fn draw_disk_io<B: Backend>(f: &mut Frame<B>, area: Rect, data: &AppData, config: &Config) {
    let disk_block = Block::default()
        .title(" Disk I/O ")
        .borders(Borders::ALL)
        .border_style(config.theme.border_style());

    let inner_area = disk_block.inner(area);
    f.render_widget(disk_block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)].as_ref())
        .split(inner_area);

    let read_text = format!(
        "Read Speed\n\n{}/s",
        format_bytes(data.disk_io.read_speed)
    );
    let read_paragraph = Paragraph::new(read_text)
        .style(config.theme.disk_read_style())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(read_paragraph, chunks[0]);

    let write_text = format!(
        "Write Speed\n\n{}/s",
        format_bytes(data.disk_io.write_speed)
    );
    let write_paragraph = Paragraph::new(write_text)
        .style(config.theme.disk_write_style())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(write_paragraph, chunks[1]);
}

fn draw_network_io<B: Backend>(f: &mut Frame<B>, area: Rect, data: &AppData, config: &Config) {
    let title = if data.network_io.is_docker_container {
        " Network I/O (Container) "
    } else {
        " Network I/O "
    };
    
    let network_block = Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_style(config.theme.border_style());

    let inner_area = network_block.inner(area);
    f.render_widget(network_block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 2), Constraint::Ratio(1, 2)].as_ref())
        .split(inner_area);

    let rx_text = if data.network_io.is_docker_container {
        format!(
            "↓ Download\n\n{}/s\n(Container network only)",
            format_bytes(data.network_io.rx_speed)
        )
    } else {
        format!(
            "↓ Download\n\n{}/s",
            format_bytes(data.network_io.rx_speed)
        )
    };
    
    let rx_paragraph = Paragraph::new(rx_text)
        .style(config.theme.disk_read_style())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(rx_paragraph, chunks[0]);

    let tx_text = if data.network_io.is_docker_container {
        format!(
            "↑ Upload\n\n{}/s\n(Container network only)",
            format_bytes(data.network_io.tx_speed)
        )
    } else {
        format!(
            "↑ Upload\n\n{}/s",
            format_bytes(data.network_io.tx_speed)
        )
    };
    
    let tx_paragraph = Paragraph::new(tx_text)
        .style(config.theme.disk_write_style())
        .alignment(Alignment::Center)
        .wrap(Wrap { trim: true });
    f.render_widget(tx_paragraph, chunks[1]);
}

fn draw_process_list<B: Backend>(f: &mut Frame<B>, area: Rect, data: &AppData, config: &Config) {
    let process_block = Block::default()
        .title(" Processes (↑↓: Select, F9: Kill) ")
        .borders(Borders::ALL)
        .border_style(config.theme.border_style());

    let inner_area = process_block.inner(area);
    f.render_widget(process_block, area);

    let header = Row::new(vec!["PID", "Name", "CPU%", "Memory"])
        .style(config.theme.text_style().add_modifier(Modifier::BOLD));

    let rows = data.processes.iter().map(|p| {
        Row::new(vec![
            p.pid.to_string(),
            p.name.clone(),
            format!("{:.1}", p.cpu_usage),
            format!("{:.2} MB", p.memory as f64 / (1024.0 * 1024.0)),
        ])
    });

    let table = Table::new(rows)
        .header(header)
        .block(Block::default())
        .widths(&[
            Constraint::Length(8),
            Constraint::Min(20),
            Constraint::Length(8),
            Constraint::Length(15),
        ])
        .highlight_style(config.theme.highlight_style().add_modifier(Modifier::REVERSED))
        .highlight_symbol(">> ");

    let mut state = TableState::default();
    state.select(Some(data.selected_process.min(data.processes.len().saturating_sub(1))));
    
    f.render_stateful_widget(table, inner_area, &mut state);
}

fn draw_operation_log<B: Backend>(f: &mut Frame<B>, area: Rect, data: &AppData, config: &Config) {
    let log_block = Block::default()
        .title(" Operation Log ")
        .borders(Borders::ALL)
        .border_style(config.theme.border_style());

    let log_text = match &data.operation_log {
        Some((msg, success)) => {
            let style = if *success {
                Style::default().fg(Color::Green)
            } else {
                Style::default().fg(Color::Red)
            };
            Paragraph::new(msg.as_str())
                .style(style)
                .alignment(Alignment::Left)
        }
        None => {
            Paragraph::new(" Ready - Use ↑↓ to select process, F9 to kill ")
                .style(config.theme.text_style())
                .alignment(Alignment::Left)
        }
    };

    f.render_widget(log_block, area);
    let inner_area = log_block.inner(area);
    f.render_widget(log_text, inner_area);
}

fn bytes_to_gb(bytes: u64) -> f64 {
    bytes as f64 / (1024.0 * 1024.0 * 1024.0)
}

fn format_bytes(bytes: u64) -> String {
    if bytes < 1024 {
        format!("{} B", bytes)
    } else if bytes < 1024 * 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else if bytes < 1024 * 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.2} GB", bytes as f64 / (1024.0 * 1024.0 * 1024.0))
    }
}
