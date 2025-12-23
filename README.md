# SourceDump

A fast command-line tool that scans a directory and dumps all source code into a single file.

## Installation

```bash
cargo install sourcedump
```

## Usage

Dump the current directory to terminal:
```bash
sourcedump
```

Specify a directory and output file:

```bash
sourcedump --path ./my-project --output code.txt
```

### Output Formats

You can change the output format using the `--format` flag.

*   **Text (default):** Plain text with file headers.
    ```bash
    sourcedump --format text
    ```

*   **Markdown:** Generates a Markdown file with syntax-highlighted code blocks. Good for documentation.
    ```bash
    sourcedump --format markdown --output CODE.md
    ```

*   **JSON:** Generates a structured JSON array containing file paths, languages, and raw content. This is best for feeding code into AI/LLMs.
    ```bash
    sourcedump --format json --output context.json
    ```

### Excluding Files

Use glob patterns to exclude specific files or folders:

```bash
sourcedump --exclude "node_modules/*" --exclude "*.log"
```

*Note: By default, the tool automatically respects `.gitignore` files.*

## Options

```
USAGE:
    sourcedump [OPTIONS]

OPTIONS:
    -p, --path <PATH>            Directory to scan [default: current directory]
    -o, --output <PATH>          Output file path [default: stdout]
    -f, --format <FORMAT>        Output format: text, json, or markdown [default: text]
        --exclude <PATTERNS>     Files or patterns to exclude
        --include <PATTERNS>     Files or patterns to include (overrides excludes)
    -h, --help                   Print help
    -V, --version                Print version
```
```