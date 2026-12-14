# Line Analyzer

**Difficulty** ★☆☆☆☆

Read a line from standard input, count its words and characters, and print the original text alongside the counts. The exercise is to keep one owned input buffer and let the analysis function inspect it through a shared borrow.

## Input

Read the first line of valid UTF-8 input. Remove its `LF` or `CRLF` line ending if present. Preserve all other characters, including leading spaces, trailing spaces, tabs, and an isolated carriage return. Treat empty input as an empty line.

A word is a run of non-whitespace characters, as returned by Rust’s `str::split_whitespace`. Count Unicode scalar values, as `str::chars` does. Each space, tab, and combining mark counts as one character.

## Output

Print exactly three lines in this format, each followed by a newline. Place the preserved input text directly between the brackets on the last line.

```text
Words: <word count>
Characters: <character count>
Original: [<line text>]
```

For the input `rust is fun`, print the following.

```text
Words: 3
Characters: 11
Original: [rust is fun]
```

## Implementation requirements

- Read into a `String` and pass a view of its contents to `fn analyze(line: &str) -> (usize, usize)`. Return the word count first and the character count second.
- After `analyze` returns, use text from the same input buffer to print the last line. Avoid cloning the buffer or allocating a second `String` for the line.

Run the fixtures from the repository root.

```sh
./run_tests.sh line_analyzer
```

The fixtures exercise ordinary text, blank input, immediate EOF, repeated and Unicode whitespace, Unicode scalar counting, Windows line endings, and input without a final newline. The harness compares the full output, including whitespace.

## Compiler exercises

Before implementing the program, read the four files in [`compiler_checks`](compiler_checks/). For each file, predict whether it compiles or prints anything. Identify which binding owns the value or borrows it, which uses are allowed, and where each borrow ends. For any rejected file, describe one change that would make it compile without cloning the value.

From the repository root, check one file at a time by changing the filename in this command. Run the resulting binary only when compilation succeeds.

```sh
rustc --edition 2024 line_analyzer/compiler_checks/01_number.rs -o /tmp/line-analyzer-01 && /tmp/line-analyzer-01
```

Once the fixtures pass, trace your own code in the same way. Identify the owner of the input, the mutable borrow used while reading it, and the shared borrow used while counting. Explain why the last print can still read from the input buffer.
