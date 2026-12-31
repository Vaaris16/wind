# wind

## Project Idea

As a developer, I use the shell almost every day. Whenever I run a command in the CLI, I often find myself wondering how it actually works and what happens behind the scenes. This curiosity motivated me to build Wind from scratch.

I chose Rust because it is a fast, compiled language that offers a wide range of features useful for building a shell. Through this project, I wanted to explore the inner workings of a shell, understand why it behaves the way it does, and improve my Rust programming skills along the way.

## Challenges

While implementing the `echo` command, I faced a major challenge: handling single and double quotes. After some research, I managed to overcome that hurdle, but it raised another question: how could I parse user input differently depending on which quotes were used?

This led me to build my first-ever lexer, which became an important part of Wind's command parsing system.

## Tech Stack

**Languages**

- Rust (Edition 2024)

**Dependencies**

- is_executable (v1.0.6) — Used to check whether a file is executable.
- rustyline (19.0.0) - Used to implement autocomplete. 

**Build system**

- Cargo — Rust's package manager and build system.

## AI Disclosure

All implementation and coding decisions were made by me.

## Demo

**Latest Demo**
https://github.com/user-attachments/assets/91c97564-9c2f-4044-9316-719da486f835

**Demos**
https://github.com/user-attachments/assets/a82785e5-44d5-49fc-9007-c1ad173f3402

<img src="assets/demo-1-image.png" alt="Demo 1" style="width: 90%; height: 90%;" />

<img src="assets/demo-2-image.png" alt="Demo 2" style="width: 90%; height: 90%;" />

## Installation and Setup

**Prerequisites**
- Git
- Rust toolchain (includes Cargo)

**Usage**

```bash
git clone https://github.com/Vaaris16/wind.git
cd wind
cargo build --release
cargo run --release
```
