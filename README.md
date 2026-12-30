# rsvp-term

A terminal UI for RSVP (Rapid Serial Visual Presentation) speed reading of Markdown and EPUB files.

![Demo](assets/demo.gif)

## What is RSVP?

**RSVP** = **R**ead **S**i **V**ous **P**lait (French for "read, if you please") — and also known as Rapid Serial Visual Presentation.

RSVP displays text one word at a time at a fixed position, eliminating eye movement and enabling faster reading. This implementation uses ORP (Optimal Recognition Point) highlighting - the letter your eye naturally focuses on is highlighted in red and centered.

## Features

- **ORP-centered display** - Spritz-style word presentation with optimal recognition point
- **Markdown support** - Parses CommonMark with GFM tables
- **Frontmatter** - Skips a YAML frontmatter block at the start of a Markdown file
- **EPUB support** - Read EPUB books directly, or export chapters to Markdown
- **Context display** - Faded surrounding text above/below current word
- **Outline navigation** - Jump between sections via heading outline
- **Adaptive timing** - Longer words, punctuation, and paragraph breaks get extra display time
- **Vim-style controls** - Familiar keybindings for navigation

## Installation

Download a binary from the [latest release](https://github.com/Mootikins/rsvp-term/releases/latest), or run the installer:

```bash
# Linux and macOS (Apple silicon)
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/Mootikins/rsvp-term/releases/latest/download/rsvp-term-installer.sh | sh
```

```powershell
# Windows
powershell -ExecutionPolicy Bypass -c "irm https://github.com/Mootikins/rsvp-term/releases/latest/download/rsvp-term-installer.ps1 | iex"
```

To install from source, use Rust 1.89 or later:

```bash
cargo install --path .
```

Or build from source:

```bash
cargo build --release
./target/release/rsvp-term document.md
```

## Usage

```bash
# Read a Markdown file
rsvp-term document.md

# Read Markdown from stdin
curl -s https://example.com/article.md | rsvp-term
pandoc input.docx -t markdown | rsvp-term -

# Read an EPUB book
rsvp-term book.epub

# Export EPUB chapters to Markdown files
rsvp-term book.epub --export-md
```

## Controls

| Key | Action |
|-----|--------|
| `Space` | Pause/Resume |
| `j` / `↓` | Slower (-25 WPM) |
| `k` / `↑` | Faster (+25 WPM) |
| `h` / `←` | Rewind ~10 words |
| `l` / `→` | Skip ~10 words |
| `o` | Toggle outline view |
| `Enter` | Jump to section (in outline) |
| `q` | Quit |
| `?` | Toggle help |
| `Ctrl+C` | Force quit |

## How It Works

1. **Parsing** - Markdown/EPUB is parsed into tokens with style (bold, italic, code, link) and block context (paragraph, list, quote, heading)

2. **Timing** - Each word gets a base duration (60000ms / WPM) plus modifiers:
   - Long words: +10-20ms per character over 6
   - Punctuation: +150-200ms for commas, periods, etc.
   - Structure: +150-300ms for new blocks/paragraphs

3. **ORP Calculation** - The optimal recognition point is ~1/3 into the word:
   - 1-3 chars: position 0
   - 4-6 chars: position 1
   - 7-9 chars: position 2
   - 10+ chars: position 3

4. **Display** - Word is centered on ORP position, with context lines fading by distance

## Dependencies

- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [crossterm](https://github.com/crossterm-rs/crossterm) - Cross-platform terminal handling
- [markdown-it](https://github.com/nickklemm/markdown-it) - CommonMark parser
- [epub](https://github.com/nickklemm/epub) - EPUB reader
- [clap](https://github.com/clap-rs/clap) - CLI argument parsing

## Release

1. Set the version in `Cargo.toml`.
2. Add the version to `CHANGELOG.md`.
3. Push the commit to `master`.
4. Push a tag with the same version, such as `v0.8.0`.

The release workflow runs the tests, builds the binaries and creates the GitHub release.

## License

MIT
