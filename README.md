# canvas-cli

A command-line interface for interacting with Canvas LMS as a student. Designed for both human use and AI agent consumption.

## Installation

### Using Nix (recommended)

```bash
# Run directly
nix run github:jaren/canvas-cli

# Install to profile
nix profile install github:jaren/canvas-cli

# Or add to your flake inputs
{
  inputs.canvas-cli.url = "github:jaren/canvas-cli";
}
```

### From source

```bash
git clone https://github.com/jaren/canvas-cli
cd canvas-cli
cargo build --release
```

## Configuration

canvas-cli needs an API token and your Canvas instance URL.

### Option 1: Environment variables / .env file

Create a `.env` file in your working directory:

```env
ACCESS_TOKEN=your_canvas_api_token
CANVAS_URL=https://your-canvas-instance.edu
```

Or export them directly:

```bash
export ACCESS_TOKEN=your_canvas_api_token
export CANVAS_URL=https://your-canvas-instance.edu
```

### Option 2: Interactive setup

```bash
canvas-cli config
```

This saves credentials to `~/.config/canvas-cli/config.toml`.

### Getting an API token

1. Log in to your Canvas instance
2. Go to Account > Settings
3. Scroll to "Approved Integrations"
4. Click "+ New Access Token"
5. Enter a purpose and optional expiry, then generate

## Usage

By default, all commands output JSON for easy parsing by scripts and AI agents. Add `--pretty` for human-readable output.

### Commands

```bash
# List your courses
canvas-cli courses
canvas-cli courses --pretty

# View a specific course
canvas-cli courses <course_id>

# List assignments for a course
canvas-cli assignments -c <course_id>

# View a specific assignment
canvas-cli assignments <assignment_id> -c <course_id>

# View your submissions/grades
canvas-cli submissions -c <course_id>
canvas-cli submissions -c <course_id> -a <assignment_id>

# List course files
canvas-cli files -c <course_id>

# Download a file
canvas-cli files download <file_id>
canvas-cli files download <file_id> -o output.pdf

# Get file info
canvas-cli files info <file_id>

# List course modules
canvas-cli modules -c <course_id>

# View module items
canvas-cli modules <module_id> -c <course_id>

# List announcements
canvas-cli announcements
canvas-cli announcements -c <course_id>

# View upcoming calendar events
canvas-cli calendar
canvas-cli calendar -d 30  # next 30 days

# View your todo items
canvas-cli todo

# View your profile
canvas-cli profile
```

### Output Format

**JSON (default)** - Structured output for programmatic use:

```bash
$ canvas-cli courses
[{"id":12345,"name":"Introduction to Computer Science",...}]
```

**Pretty** - Human-readable format:

```bash
$ canvas-cli courses --pretty
Your Courses:
----------------------------------------------------------------------
[12345] Introduction to Computer Science
        Term: Fall 2024 | Code: CS101
```

## Examples

### Get all upcoming assignments

```bash
canvas-cli todo | jq '.[] | {name: .assignment.name, due: .assignment.due_at}'
```

### Download all files from a course

```bash
canvas-cli files -c 12345 | jq -r '.[].id' | xargs -I {} canvas-cli files download {}
```

### List assignments due this week

```bash
canvas-cli assignments -c 12345 | jq '[.[] | select(.due_at != null)] | sort_by(.due_at)'
```

## Development

```bash
# Enter dev shell
nix develop

# Build
cargo build

# Run
cargo run -- courses --pretty

# Build release
nix build
```

## License

MIT
