# Captain's Log - Development Notes

## Project Overview
A terminal-based journaling application written in Rust with SQLite storage.

## Testing changes
Always run `cl` against a scratch database when testing, by passing `-d` (e.g. `./target/debug/cl -d /tmp/cl-test.db list`). Every command opens and migrates its database, so a run without `-d` writes to the real journal at the configured or default path. `cargo test` is safe: the tests use in-memory databases.

## Current Status
✅ **Phase 1 Complete** - Core functionality implemented and tested
✅ **Phase 2 Complete** - Advanced features implemented and tested
✅ **Configuration System** - Global configuration file support added
✅ **Journal Categories** - Support for organizing entries by journal type
✅ **Export System** - JSON, Markdown, and ORG export functionality with filtering support and optimized timestamp ordering
✅ **Import System** - ORG-journal and DayOne JSON import functionality with date and journal filtering
✅ **Database Override** - CLI parameter to override database location for any command
✅ **Quick Entry Creation** - Create entries with inline content or using external editor
✅ **Tags** - Inline `#tags` plus explicit `--tag`, filtering (AND) in list/search/export, `cl tags` management, web UI chips/filter/form field, ORG/DayOne import, ORG/Markdown/JSON export
✅ **Stardate Mode Integration** - Consistent stardate formatting across all entry display commands
✅ **Statistics** - `cl stats`: totals, per-journal counts, streaks, average length, busiest weekday, top tags
✅ **Web UI** - `cl serve` LCARS interface (`--port`, `--host`, `--open-browser`); listens on 127.0.0.1 unless `--host` says otherwise
✅ **Journals table** - Journals are rows with optional description and color; `cl journals` manages them

## Build & Test Commands

### Build the project
```bash
cargo build
```

### Run the application
```bash
# Quick entry creation (inline content)
./target/debug/cl new "Your journal entry content"
./target/debug/cl new "Your journal entry content" --journal Work
./target/debug/cl new "Personal note" --journal Personal

# Create new entry (opens external editor)
./target/debug/cl new
./target/debug/cl new --journal Work

# List all entries
./target/debug/cl list

# List entries by journal category
./target/debug/cl list --journal Work
./target/debug/cl list --journal Personal

# List entries with date filtering (supports both absolute and relative dates)
./target/debug/cl list --since 2025-01-01
./target/debug/cl list --until 2025-12-31
./target/debug/cl list --date 2025-09-09

# List entries with relative date filtering
./target/debug/cl list --since "last week"
./target/debug/cl list --since "yesterday"
./target/debug/cl list --date "today"
./target/debug/cl list --since "7 days ago"
./target/debug/cl list --since "2 weeks ago"
./target/debug/cl list --until "tomorrow"

# Combine filters (date and journal)
./target/debug/cl list --journal Work --since 2025-01-01
./target/debug/cl list --journal Personal --date 2025-09-09
./target/debug/cl list --journal Work --since "last month"

# Show specific entry
./target/debug/cl show <id>
./target/debug/cl show last                          # the newest entry

# Search entries
./target/debug/cl search "<query>"

# Edit entry (opens external editor)
./target/debug/cl edit <id>
./target/debug/cl edit last                          # fix a typo in what you just wrote

# Delete entry
./target/debug/cl delete <id>

# Move entry to different journal
./target/debug/cl move <id> <target_journal>

# Calendar view
./target/debug/cl calendar
./target/debug/cl calendar --year 2024 --month 12
./target/debug/cl calendar --journal Work

# Configuration management
./target/debug/cl config show
./target/debug/cl config set editor.command "code --wait"
./target/debug/cl config set database.path "/custom/path/journal.db"
./target/debug/cl config set display.stardate_mode true
./target/debug/cl config path

# Export entries to JSON, Markdown, or ORG format
./target/debug/cl export --output entries.json --format json
./target/debug/cl export --output entries.md --format markdown
./target/debug/cl export --output entries.org --format org
./target/debug/cl export --output work_entries.json --journal Work --format json
./target/debug/cl export --output work_entries.md --journal Work --format markdown
./target/debug/cl export --output work_entries.org --journal Work --format org
./target/debug/cl export --output recent.json --since 2025-09-01 --format json
./target/debug/cl export --output recent.md --since 2025-09-01 --format markdown
./target/debug/cl export --output filtered.org --journal Personal --since 2025-09-01 --until 2025-09-30 --format org

# Import entries from ORG or DayOne formats
./target/debug/cl import path/to/file.org --format org
./target/debug/cl import path/to/journal.json --format dayone
./target/debug/cl import file.org --format org --journal Work
./target/debug/cl import file.org --format org --date 2025-09-09

# Audio recording and playback
./target/debug/cl record
./target/debug/cl record --journal Work
./target/debug/cl record --no-transcribe
./target/debug/cl record --max-duration 300
./target/debug/cl play <id>

# Override database location (global parameter for any command)
./target/debug/cl -d "path/to/custom.db" new "Entry with custom database"
./target/debug/cl --database "/tmp/temp.db" list
./target/debug/cl -d "backup.db" export --output backup.json --format json

# Tags: #tags written in the text are picked up automatically; --tag adds extra ones
./target/debug/cl new "Call with Ana about #pricing" --tag urgent
./target/debug/cl list --tag pricing --tag urgent     # entries having ALL the tags
./target/debug/cl search "call" --tag pricing
./target/debug/cl export --output p.json --tag pricing --format json
./target/debug/cl tags                                # tags with entry counts
./target/debug/cl tags add <id> <tag>...
./target/debug/cl tags remove <id> <tag>...           # not for #tags written in the text
./target/debug/cl tags rename <old> <new>             # also rewrites #old in entry texts; merges
./target/debug/cl tags reindex                        # rescan all texts (entries saved before tagging)
# Web UI (cl serve): tag chips on entries, a TAGS filter panel (?tag=name, one tag at a time),
# and a TAGS field in the entry form (extra tags; #tags in the content count too).
# Export: JSON has "tags"; Markdown adds a "Tags:" line for tags not already in the text;
# ORG writes native headline tags (:a:b:, '-' becomes '_'). Import reads ORG headline tags and DayOne "tags".

# Journals: a table of their own (created on first use, names case-insensitive)
./target/debug/cl journals                            # names, entry counts, descriptions, colors
./target/debug/cl journals add Away --description "Away missions" --color cyan
./target/debug/cl journals set Work --color "#ff9900" # --description/--color; "" clears
./target/debug/cl journals rename Work Duty           # refuses to rename onto an existing journal
./target/debug/cl journals delete Away                # only empty journals
# Colors: #rrggbb, #rgb or black/red/green/yellow/blue/magenta/cyan/white.
# Web UI: a journal's color paints its sidebar button; the description is its tooltip.

# Statistics: totals, per-journal counts, streaks, avg length, busiest weekday, top tags
./target/debug/cl stats
./target/debug/cl stats --journal Work --since "last month"

# Whisper models (stored in <data dir>/models/ggml-<name>.bin; download is native, no curl needed)
./target/debug/cl models                              # installed (active marked) + built-in list of main models
./target/debug/cl models list --remote                # live list from Hugging Face, incl. quantized variants (falls back to built-in)
./target/debug/cl models install small.en [--select] [--force]
./target/debug/cl models use small.en                 # sets audio.whisper_model
./target/debug/cl models remove tiny.en [--force]     # --force needed for the active model
./target/debug/cl models path

# Show help
./target/debug/cl --help
```

### Development Commands
```bash
# Run tests
cargo test

# Check for linting issues
cargo clippy

# Format code
cargo fmt
```

## Project Structure
```
src/
├── main.rs              # CLI entry point and argument parsing
├── audio/
│   ├── mod.rs           # Audio module root and public API
│   ├── storage.rs       # Audio file management and path handling
│   ├── platform.rs      # Platform detection and tool selection
│   ├── models.rs        # Whisper model files: paths, listing, download (ureq), removal
│   ├── recording.rs     # Audio recording implementation
│   ├── playback.rs      # Audio playback implementation
│   └── transcription.rs # Whisper integration for speech-to-text
├── cli/
│   ├── mod.rs           # Command handling and help text
│   ├── dateparser.rs    # Date parsing utilities
│   ├── display.rs       # Uncolored entry display helpers (dates, stardates, previews, match ranges)
│   ├── editor.rs        # $EDITOR round-trip for new/edit, returns results instead of printing
│   ├── formatting.rs    # Markdown rendering utilities
│   ├── frontmatter.rs   # YAML frontmatter parsing and formatting
│   ├── stardate.rs      # Stardate conversion system
│   └── commands/        # One module per command group
│       ├── audio.rs     # record / play
│       ├── config.rs    # config show / set / path
│       ├── edit.rs      # new / edit / delete / move
│       ├── import_export.rs
│       ├── journals.rs  # journals list / add / set / rename / delete
│       ├── list.rs      # list / search / show / calendar
│       ├── models.rs    # models list / install / remove / use / path
│       ├── stats.rs     # stats (computation is a pure fn with unit tests)
│       └── tags.rs      # tags list / add / remove / rename / reindex
├── config/
│   └── mod.rs           # Configuration management and file handling
├── database/
│   └── mod.rs           # SQLite connection and migrations
├── export/
│   └── mod.rs           # Export functionality (JSON, Markdown, and ORG formats)
├── import/
│   └── mod.rs           # Import functionality (ORG-journal and DayOne formats)
├── journal/
│   ├── mod.rs           # Entry model and CRUD operations
│   ├── journals.rs      # Journal table: metadata, rename, delete
│   └── tags.rs          # Tag parsing, normalization and renaming
├── server/
│   ├── mod.rs           # Web UI (`cl serve`) routes
│   ├── templates.rs     # HTML templates
│   └── static/          # CSS/JS assets, compiled into the binary
│       └── vendor/      # htmx 2 and the Antonio/Exo 2 fonts (served at /static/, no CDN)
└── time.rs              # Timezone-aware date helpers shared across modules
```

## Database
- Default Location: `~/.local/share/captains-log/journal.db`
- Configurable via `database.path` setting
- Override per-command with `-d` or `--database` parameter
- Schema: entries (id, timestamp, title, content, audio_path, image_paths, journal_id, created_at, updated_at),
  journals (id, name UNIQUE NOCASE, description, color, created_at), tags, entry_tags
- Versioned migrations (`PRAGMA user_version`, `MIGRATIONS` in `src/database/mod.rs`) run on every open,
  with foreign keys off; migration 3 moved the old `entries.journal` text into the journals table
- Entries without a journal go to "Personal"
- Any command opens (and migrates) the database, even `config show`

## Configuration
- Location: `~/.config/captains-log/config.json` (Linux/macOS) or `%APPDATA%\captains-log\config.json` (Windows)
- JSON format with automatic creation of defaults
- Available settings:
  - `database.path` - Custom database location
  - `editor.command` - Custom editor for entry editing
  - `display.colors_enabled` - Enable/disable colored output
  - `display.date_format` - Custom date format string
  - `display.stardate_mode` - Enable/disable stardate display format
  - `display.entries_per_page` - Pagination limit
  - `display.timezone` - IANA timezone used for dates and "today" (e.g. `Europe/Rome`; `auto` = system local time)
  - `audio.whisper_command` - Path to whisper.cpp binary (auto-detected by default)
  - `audio.whisper_model` - Whisper model to use (default: "base.en")
  - `audio.recording_tool` - Custom recording tool command (auto-detected by default)
  - `audio.playback_tool` - Custom playback tool command (auto-detected by default)
  - `audio.max_recording_seconds` - Maximum recording duration (default: 600)
  - `audio.sample_rate` - Audio sample rate in Hz (default: 16000)

## Date Filtering
All date-based filters (--date, --since, --until) support both absolute and relative date formats:

### Absolute Dates
- Standard format: `YYYY-MM-DD` (e.g., `2025-01-15`)

### Relative Dates
- **Simple**: `today`, `yesterday`, `tomorrow`
- **Week-based**: `this week`, `last week`, `next week`
- **Month-based**: `last month`, `next month`
- **Year-based**: `last year`, `next year`
- **Days offset**: `X days ago`, `X days from now` (e.g., `7 days ago`)
- **Weeks offset**: `X weeks ago`, `X weeks from now` (e.g., `2 weeks ago`)

### Examples
```bash
# Show entries from yesterday
./target/debug/cl list --since yesterday

# Show entries from the last week
./target/debug/cl list --since "last week"

# Show entries from 7 days ago until today
./target/debug/cl list --since "7 days ago"

# Export entries from last month
./target/debug/cl export --output last_month.json --since "last month" --format json
```

Per-feature implementation and manual-test notes: `docs/feature-log.md`.

## Future Enhancement Ideas
- [ ] Additional export formats (CSV, XML)
- [ ] Additional import formats (Joplin, Notion, etc.)
- [ ] Full-text search improvements
- [ ] Image attachment support
- [ ] Entry templates for common journal types
- [ ] Audio compression (WAV to Opus conversion)
- [ ] Background transcription for long recordings
- [ ] Multi-language support for transcription
- [ ] Audio duration display in all views
- [ ] Batch transcription command for existing audio files
