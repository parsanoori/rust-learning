# Line Analyzer

**Difficulty** ★☆☆☆☆

Given a line of text, print its word count, its character count, and the text itself.

## Input

The input contains one line `S` with `1 ≤ |S| ≤ 100`. Each word consists of English letters (`A`–`Z` or `a`–`z`). A single space separates each pair of words, and the line starts and ends with a letter.

## Output

Print the number of words, the number of characters in `S` including spaces, and `S` itself. Use the following format.

```text
Words: <word count>
Characters: <character count>
Original: [<line text>]
```

### Sample input

```text
rust is fun
```

### Sample output

```text
Words: 3
Characters: 11
Original: [rust is fun]
```

## Borrowing goal

Store `S` in a `String`. Pass a shared reference to a counting function that returns the word count and character count in a tuple. After the call, use the same `String` to print the last line.

## Tests

Run the fixtures from the repository root.

```sh
./run_tests.sh line_analyzer
```

## Optional compiler exercises

Before implementing the program, read the four files in [`compiler_checks`](compiler_checks/). For each file, predict whether it compiles or prints anything. Identify which binding owns the value or borrows it, which uses are allowed, and where each borrow ends. For any rejected file, describe one change that would make it compile without cloning the value.

From the repository root, check one file at a time by changing the filename in this command. Run the resulting binary only when compilation succeeds.

```sh
rustc --edition 2024 line_analyzer/compiler_checks/01_number.rs -o /tmp/line-analyzer-01 && /tmp/line-analyzer-01
```

Once the fixtures pass, trace your own code in the same way. Identify the owner of the input, the mutable borrow used while reading it, and the shared borrow used while counting. Explain why the last print can still read from the input buffer.
