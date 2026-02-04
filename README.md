# OpenAPI2MD

<p align="center">
  <strong>Convert OpenAPI specifications to beautiful Markdown documentation</strong>
</p>

<p align="center">
  <a href="./README.md">English</a> | <a href="./README.zh-CN.md">简体中文</a>
</p>

---

## Overview

OpenAPI2MD is a command-line tool that converts OpenAPI 3.0 specifications (YAML format) into well-structured Markdown documentation. It automatically generates API documentation with grouped services, request/response examples, and schema references.

## Features

- 🚀 **Fast & Lightweight** - Written in Rust for optimal performance
- 📚 **Service Grouping** - Automatically groups API endpoints by OpenAPI tags
- 📝 **JSON Examples** - Generates JSONC examples for request and response bodies
- 🔗 **Schema Linking** - Cross-references schemas with clickable links
- 📑 **Table of Contents** - Optional TOC generation for easy navigation
- 🎨 **Clean Output** - Produces beautiful, readable Markdown

## Installation

### From Source

```bash
git clone https://github.com/yourusername/openapi2md.git
cd openapi2md
cargo build --release
```

The binary will be available at `target/release/openapi2md`.

### Prerequisites

- Rust 1.70+ (for building from source)

## Usage

### Basic Usage

```bash
openapi2md -i openapi.yaml -o api.md
```

### Command Line Options

```
Options:
  -i, --input <INPUT>      Path to the OpenAPI input file [default: ./openapi.yaml]
  -o, --output <OUTPUT>    Path to the Markdown output file [default: ./openapi.md]
      --toc                Include Table of Contents
      --schemas            Include Schemas section
  -h, --help               Print help
  -V, --version            Print version
```

### Examples

Generate documentation with table of contents:

```bash
openapi2md -i spec.yaml -o docs.md --toc
```

Generate with schema references:

```bash
openapi2md -i spec.yaml -o docs.md --toc --schemas
```

## Input Format

OpenAPI2MD accepts OpenAPI 3.0 specifications in YAML format. The tool uses tags to group operations into services.

Example OpenAPI snippet:

```yaml
openapi: "3.0.0"
info:
  title: Pet Store API
  version: "1.0.0"
tags:
  - name: Pets
    description: Operations about pets
paths:
  /pets:
    get:
      tags:
        - Pets
      summary: List all pets
      responses:
        "200":
          description: A list of pets
```

## Output Format

The generated Markdown includes:

- API title and version
- Service sections grouped by tags
- Operation details (method, path, summary, description)
- Parameter tables with types and descriptions
- JSONC examples for request/response bodies
- Schema reference section (optional)

## Development

### Building

```bash
cargo build --release
```

### Testing

```bash
cargo test
```

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Contributing

Contributions are welcome! Please feel free to submit a Pull Request.

## Acknowledgments

- Built with [openapiv3](https://crates.io/crates/openapiv3) for OpenAPI parsing
- CLI powered by [clap](https://crates.io/crates/clap)
