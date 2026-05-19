mod config;
mod system;
mod ui;

use crossterm::{
    event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::{Backend, CrosstermBackend},
    Terminal,
};
use std::{
    io,
    time::{Duration, Instant},
};
use config::Config;
use system::{SystemMonitor, KillResult};
use ui::{AppData, draw};

fn main() -> anyhow::Result<()> {
    let config = Config::load();
    
    let mut terminal = init_terminal()?;
    
    let res = run_app(&mut terminal, config);
    
    restore_terminal(&mut terminal)?;
    
    if let Err(err) = res {
        println!("{:?}", err);
    }
    
    Ok(())
}

fn init_terminal() -> Result<Terminal<CrosstermBackend<io::Stdout>>, io::Error> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let terminal = Terminal::new(backend)?;
    Ok(terminal)
}

fn restore_terminal<B: Backend>(terminal: &mut Terminal<B>) -> Result<(), io::Error> {
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

fn run_app<B: Backend>(terminal: &mut Terminal<B>, config: Config) -> anyhow::Result<()> {
    let mut last_tick = Instant::now();
    let tick_rate = Duration::from_millis(config.refresh_rate);
    
    let mut monitor = SystemMonitor::new();
    let mut app_data = AppData::new();
    
    loop {
        let timeout = tick_rate
            .checked_sub(last_tick.elapsed())
            .unwrap_or_else(|| Duration::from_secs(0));
        
        if crossterm::event::poll(timeout)? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') => {
                        return Ok(());
                    }
                    KeyCode::Up => {
                        if app_data.selected_process > 0 {
                            app_data.selected_process -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if app_data.selected_process < app_data.processes.len().saturating_sub(1) {
                            app_data.selected_process += 1;
                        }
                    }
                    KeyCode::F(9) => {
                        if let Some(process) = app_data.processes.get(app_data.selected_process) {
                            let pid = process.pid;
                            let result = monitor.kill_process(pid);
                            match result {
                                KillResult::Success => {
                                    app_data.operation_log = Some((format!("[OK] Successfully killed process {} ({})", pid, process.name), true));
                                }
                                KillResult::ProcessNotFound => {
                                    app_data.operation_log = Some((format!("[ERROR] Process {} not found", pid), false));
                                }
                                KillResult::Failed(msg) => {
                                    app_data.operation_log = Some((format!("[ERROR] Failed to kill process {}: {}", pid, msg), false));
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        
        if last_tick.elapsed() >= tick_rate {
            monitor.refresh();
            
            app_data.cpu_cores = monitor.get_cpu_cores();
            app_data.cpu_avg = monitor.get_cpu_average();
            app_data.memory = monitor.get_memory();
            app_data.disk_io = monitor.get_disk_io();
            app_data.network_io = monitor.get_network_io();
            app_data.processes = monitor.get_processes();
            app_data.update_cpu_history(app_data.cpu_avg);
            
            if app_data.selected_process >= app_data.processes.len() && !app_data.processes.is_empty() {
                app_data.selected_process = app_data.processes.len() - 1;
            }
            
            last_tick = Instant::now();
        }
        
        terminal.draw(|f| draw(f, &app_data, &config))?;
    }
}
