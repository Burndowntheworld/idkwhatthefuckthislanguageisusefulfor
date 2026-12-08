# !idkwhatthefuckthislanguageisusefulfor

**A programming language with questionable practical value.**

A tiny, deeply unserious programming language written in Rust. It has one built-in function, one job, and absolutely no explanation for why it exists.

Welcome to `!idkwhatthefuckthislanguageisusefulfor` (also known as `idkwtftliuf`).

The concept is simple: write a program, execute it, and watch your strings become Base64. That's it. That's the language.

No variables. No arithmetic. No loops. No conditional statements. No useful functionality whatsoever.

At least, not yet.

---

## What is this?

`!idkwhatthefuckthislanguageisusefulfor` is an interpreted programming language designed around an intentionally minimal set of features.

It was built using Rust and includes its own lexer, parser, abstract syntax tree (AST), and interpreter.

Despite its questionable purpose, the project follows a proper language implementation structure. Source code is tokenized, parsed into an AST, and then executed by the interpreter.

The result is a functioning programming language that solves a problem nobody asked it to solve.

## The language

The language currently has exactly **one built-in function**:

### `print()`

The `print()` function accepts a string, converts it into Base64, and outputs the encoded result to the terminal.

It does not print the original string.

It does not offer an option to disable encoding.

It does not apologize.

**Example:**

```text
print("Hello, world!")
```

**Output:**

```text
SGVsbG8sIHdvcmxkIQ==
```

Congratulations. You've successfully printed something without actually printing it.

### Multiple statements

Programs can contain multiple `print()` statements. Each statement is executed in order, with each encoded string appearing on its own line.

```text
print("Hello, world!")
print("Welcome to my programming language.")
print("This is objectively useless.")
print("But it works!")
```

**Output:**

```text
SGVsbG8sIHdvcmxkIQ==
V2VsY29tZSB0byBteSBwcm9ncmFtbWluZyBsYW5ndWFnZS4=
VGhpcyBpcyBvYmplY3RpdmVseSB1c2VsZXNzLg==
QnV0IGl0IHdvcmtzIQ==
```

### Strings

String values must be enclosed in double quotation marks.

The lexer currently supports the following escape sequences:

| Escape | Meaning |
|---|---|
| `\n` | Newline |
| `\t` | Tab |
| `\"` | Double quotation mark |
| `\\` | Backslash |

For example:

```text
print("Hello\nworld!")
print("This contains a \"quotation\" mark.")
```

The resulting strings are Base64-encoded before being printed.

---

## What it cannot do

The language is intentionally limited.

As of version `0.1.0`, the following features are not supported:

| Feature | Supported? |
|---|---|
| String output through `print()` | Yes |
| Multiple print statements | Yes |
| String escape sequences | Yes |
| Variables | No |
| Integers or floating-point numbers | No |
| Arithmetic | No |
| Boolean values | No |
| Conditional statements | No |
| Loops | No |
| User-defined functions | No |
| Imports or external libraries | No |
| Direct, unencoded text output | No |

The language does not attempt to be a general-purpose programming language.

It does not attempt to compete with Python, Rust, C, JavaScript, or any other language that has a reason to exist.

For now, it does one thing.

It does that one thing consistently.

---

## Source files

Programs written in this language use the following file extension:

```text
.idkwtftliuf
```

For example:

```text
hello.idkwtftliuf
```

A source file can contain any number of valid `print()` statements.

---

## Running the language

There are two ways to run the interpreter: using Cargo or using a standalone executable.

### Option 1: Using Cargo

Clone the repository:

```bash
git clone https://github.com/Burndowntheworld/idkwhatthefuckthislanguageisusefulfor
```

Navigate into the project directory:

```bash
cd idkwhatthefuckthislanguageisusefulfor
```

Build and run a program:

```bash
cargo run -- examples/hello.idkwtftliuf
```

### Option 2: Using a standalone executable

Download the executable from the project's GitHub Releases page.

Once downloaded, open a terminal in the directory containing the executable and run:

```powershell
.\idkwhatthefuckthislanguageisusefulfor.exe examples\hello.idkwtftliuf
```

The standalone executable does not require the user to install Rust or Cargo.

*The available release downloads depend on the platforms supported by the project.*

---

## Command-line options

The interpreter includes basic command-line functionality.

| Argument | Description |
|---|---|
| `--help` or `-h` | Displays usage information |
| `--version` or `-V` | Displays the current version |
| `<file.idkwtftliuf>` | Executes a source file |

Examples:

Display help:

```powershell
.\idkwhatthefuckthislanguageisusefulfor.exe --help
```

Display version:

```powershell
.\idkwhatthefuckthislanguageisusefulfor.exe --version
```

Execute a program:

```powershell
.\idkwhatthefuckthislanguageisusefulfor.exe hello.idkwtftliuf
```

---

## Error handling

Although the language itself is questionable, its error handling is not.

The interpreter separates errors into different stages of execution.

**Lexer errors**

Occur when the source code contains invalid characters, unsupported identifiers, unknown escape sequences, or unterminated strings.

**Parser errors**

Occur when the source code does not follow the language's expected syntax.

For example, forgetting a closing parenthesis:

```text
print("Hello, world!"
```

Produces a parser error rather than silently executing an incomplete statement.

Errors include source location information where available, including line and column numbers.

---

## How it works

The interpreter is implemented in Rust and follows a conventional interpreter architecture.

Source code passes through several stages before execution:

1. **Source loading** — reads the `.idkwtftliuf` file.
2. **Lexing** — converts the source text into a sequence of tokens.
3. **Parsing** — validates the syntax and constructs an abstract syntax tree.
4. **Execution** — the interpreter walks through the resulting statements.
5. **Output** — string values are encoded using Base64 and printed to the terminal.

The project uses the following components:

- **Rust** — implementation language.
- **Base64** — string encoding.
- **Cargo** — dependency management, building, and testing.

The implementation is deliberately modular, separating the lexer, parser, AST, interpreter, and executable entry point.

---

## Project structure

```text
idkwhatthefuckthislanguageisusefulfor/
│
├── Cargo.toml
├── Cargo.lock
├── README.md
│
├── src/
│   ├── main.rs
│   ├── lib.rs
│   ├── ast.rs
│   ├── lexer.rs
│   ├── parser.rs
│   └── interpreter.rs
│
├── examples/
│   └── hello.idkwtftliuf
│
└── tests/
    └── language_tests.rs
```

Each component has a specific responsibility:

| File | Responsibility |
|---|---|
| `main.rs` | Command-line interface and program entry point |
| `lib.rs` | Exposes the language modules |
| `ast.rs` | Defines the program's abstract syntax tree |
| `lexer.rs` | Tokenizes source code |
| `parser.rs` | Parses tokens into statements |
| `interpreter.rs` | Executes parsed programs |
| `language_tests.rs` | Automated language tests |

---

## Testing

The project includes automated integration tests covering the lexer and parser.

Run the test suite using:

```bash
cargo test
```

The tests currently cover:

- Recognition of valid `print()` statements.
- Rejection of unknown identifiers.
- Detection of unterminated strings.
- Construction of valid print statements.
- Parsing multiple statements.
- Rejection of malformed syntax.

The project currently has six integration tests.

---

## Built with

**Rust.**

Because apparently everything is being rewritten in Rust these days. Operating systems, command-line utilities, databases, text editors, you name it.

At some point, someone was going to rewrite a completely useless programming language in Rust. Unfortunately, that someone was me.

Why Rust? Memory safety, performance, and the overwhelming fear of being left out of the Rust rewrite epidemic.

Even this project probably didn't need Rust.

But here we are.

---

## Philosophy

Why does this language exist?

There isn't a particularly good answer.

It started as an experiment in building a programming language from scratch. Rather than creating another language designed to make developers more productive, the goal was to create something that technically works while providing almost no practical benefit.

It has a lexer.

It has a parser.

It has an AST.

It has an interpreter.

It has automated tests.

It has a standalone executable.

And it converts your strings into Base64.

We believe this is an acceptable use of software engineering resources.

---

## Version

**Current version: `0.1.0`**

This is the initial release of the language.

The current specification is intentionally small. Future development, if any, will be guided by the project's original philosophy:

Make something that works.

Make it unnecessarily complicated.

And above all, question why anyone would use it.

---

## Final disclaimer

This programming language is not intended to improve productivity, simplify software development, or solve any meaningful technical problem.

It is provided as-is, without any guarantee that using it will improve your life in any measurable way.

In fact, it probably won't.

**Thank you for your interest in !idkwhatthefuckthislanguageisusefulfor.**

Your strings have been successfully made less readable.