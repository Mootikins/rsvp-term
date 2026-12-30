use clap::{CommandFactory, Parser as ClapParser, error::ErrorKind};
use crossterm::{
    ExecutableCommand,
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::prelude::*;
use std::{
    io::{IsTerminal, read_to_string, stdin, stdout},
    path::PathBuf,
    time::{Duration, Instant},
};

use rsvp_term::{
    app::{App, ViewMode},
    orp::calculate_orp,
    parser::{DocumentParser, EpubParser, MarkdownParser},
    timing::calculate_duration,
    types::TimedToken,
    ui,
};

/// Guard struct that ensures terminal cleanup on all exit paths (including panics).
struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = stdout().execute(LeaveAlternateScreen);
    }
}

#[derive(ClapParser)]
#[command(name = "rsvp-term")]
#[command(about = "TUI for RSVP reading of markdown and EPUB files")]
#[command(version = env!("CARGO_PKG_VERSION"))]
struct Cli {
    /// File to read (markdown or EPUB). Use `-`, or a pipe without a file, to
    /// read markdown from stdin
    file: Option<PathBuf>,

    /// Export EPUB chapters to markdown files instead of reading
    #[arg(long)]
    export_md: bool,

    /// Maximum width of context lines in characters (prevents reflow on wide terminals)
    #[arg(long, default_value_t = rsvp_term::app::DEFAULT_CONTEXT_WIDTH)]
    context_width: usize,

    /// Disable hint character gutter
    #[arg(long)]
    no_hint_chars: bool,

    /// Disable bold/italic/code styling
    #[arg(long)]
    no_styling: bool,

    /// Initial reading speed in words per minute (default: 300)
    #[arg(short = 'w', long, default_value_t = 300)]
    wpm: u16,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Parse env var args first, then CLI args (CLI wins on conflicts)
    let env_args: Vec<String> = std::env::var("RSVP_TERM_ARGS")
        .unwrap_or_default()
        .split_whitespace()
        .map(String::from)
        .collect();

    let cli_args: Vec<String> = std::env::args().collect();
    let combined: Vec<String> = std::iter::once(cli_args[0].clone())
        .chain(env_args)
        .chain(cli_args.into_iter().skip(1))
        .collect();

    let cli = Cli::parse_from(combined);

    // Find the input. `None` is stdin.
    let file = match cli.file {
        Some(file) if file.as_os_str() == "-" => None,
        None if stdin().is_terminal() => Cli::command()
            .error(
                ErrorKind::MissingRequiredArgument,
                "the following required arguments were not provided:\n  <FILE>",
            )
            .exit(),
        file => file,
    };

    // Validate file exists
    if let Some(file) = file.as_deref().filter(|file| !file.exists()) {
        eprintln!("Error: File not found: {}", file.display());
        std::process::exit(1);
    }

    // Detect file type by extension
    let epub = file.as_deref().filter(|file| {
        file.extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("epub"))
    });

    // Handle EPUB export mode
    if cli.export_md {
        let Some(epub) = epub else {
            eprintln!("Error: --export-md only works with EPUB files");
            std::process::exit(1);
        };
        let parser = EpubParser::new();
        let (book_title, count) = parser.export_chapters(epub)?;
        println!("Exported {} chapters to ./{}/", count, book_title);
        return Ok(());
    }

    // Parse document based on its source and file type
    let doc = match (epub, &file) {
        (Some(epub), _) => EpubParser::new().parse_file(epub)?,
        (None, Some(file)) => MarkdownParser::new().parse_file(file)?,
        (None, None) => MarkdownParser::new().parse_str(&read_to_string(stdin())?)?,
    };

    // Convert to timed tokens
    let wpm = cli.wpm;
    let timed_tokens: Vec<TimedToken> = doc
        .tokens
        .into_iter()
        .map(|token| {
            let duration = calculate_duration(&token, wpm);
            let orp = calculate_orp(&token.word);
            TimedToken {
                token,
                duration_ms: duration,
                orp_position: orp,
            }
        })
        .collect();

    // Initialize app
    let mut app = App::with_options(
        timed_tokens,
        doc.sections,
        cli.context_width,
        !cli.no_hint_chars,
        !cli.no_styling,
        true, // context enabled by default
    );
    app.set_wpm(cli.wpm);

    // Setup terminal
    enable_raw_mode()?;
    stdout().execute(EnterAlternateScreen)?;
    let _guard = TerminalGuard; // Cleanup guaranteed on drop
    let mut terminal = Terminal::new(CrosstermBackend::new(stdout()))?;

    // Main loop
    let mut last_advance = Instant::now();

    loop {
        // Render
        terminal.draw(|frame| ui::render(frame, &app))?;

        // Calculate time until next word using CURRENT wpm (not pre-calculated)
        let next_duration = app
            .current_token()
            .map(|t| Duration::from_millis(calculate_duration(&t.token, app.wpm())))
            .unwrap_or(Duration::from_millis(200));

        // Handle input with timeout
        let timeout = if app.is_paused() || app.view_mode() == ViewMode::Outline {
            Duration::from_millis(100)
        } else {
            let elapsed = last_advance.elapsed();
            next_duration.saturating_sub(elapsed)
        };

        if event::poll(timeout)?
            && let Event::Key(key) = event::read()?
            && key.kind == KeyEventKind::Press
        {
            // Handle Ctrl+C globally
            if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                break;
            }

            match (app.view_mode(), key.code) {
                // Global
                (_, KeyCode::Char('q')) => break,
                (_, KeyCode::Char('?')) => app.toggle_help(),

                // Reading mode
                (ViewMode::Reading, KeyCode::Char(' ')) => app.toggle_pause(),
                (ViewMode::Reading, KeyCode::Char('j') | KeyCode::Down) => app.decrease_wpm(),
                (ViewMode::Reading, KeyCode::Char('k') | KeyCode::Up) => app.increase_wpm(),
                (ViewMode::Reading, KeyCode::Char('h') | KeyCode::Left) => app.rewind_sentence(),
                (ViewMode::Reading, KeyCode::Char('l') | KeyCode::Right) => app.skip_sentence(),
                (ViewMode::Reading, KeyCode::Char('o')) => app.toggle_outline(),
                (ViewMode::Reading, KeyCode::Char('c')) => app.toggle_context_tokens(),

                // Outline mode
                (ViewMode::Outline, KeyCode::Char('j') | KeyCode::Down) => app.outline_down(),
                (ViewMode::Outline, KeyCode::Char('k') | KeyCode::Up) => app.outline_up(),
                (ViewMode::Outline, KeyCode::Enter) => app.jump_to_section(),
                (ViewMode::Outline, KeyCode::Esc | KeyCode::Char('o')) => app.toggle_outline(),

                _ => {}
            }
        }

        // Advance word if not paused and in reading mode
        if !app.is_paused()
            && app.view_mode() == ViewMode::Reading
            && last_advance.elapsed() >= next_duration
        {
            app.advance();
            last_advance = Instant::now();
        }
    }

    // Cleanup
    disable_raw_mode()?;
    stdout().execute(LeaveAlternateScreen)?;

    Ok(())
}
