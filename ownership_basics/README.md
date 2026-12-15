# Five ownership and borrowing questions

**Difficulty** ★☆☆☆☆

These questions follow the [learning roadmap](../RUST_LEARNING_ROADMAP.md). Each asks you to fill in a small function. The tests supply the inputs and check the results, so you can work through the Rust rules without writing a CLI. Each question has its own source file and can be solved independently.

Keep the given function signatures and replace `todo!()` with your code. You can rename the parameters to remove the leading underscores. Use the provided `String` wherever the question asks you to change or inspect it. Avoid cloning it or creating a replacement string.

From the repository root, run one question at a time. Start with the command below and replace `q1_copy` with the filter shown for the next question when you’re ready. A test will report `not yet implemented` until you replace its `todo!()`.

```sh
cargo test --manifest-path ownership_basics/Cargo.toml q1_copy
```

## 1. Copy an integer

In [`src/q1_copy.rs`](src/q1_copy.rs), write a helper `fn next_number(number: u32) -> u32` that adds one. Make `original_and_next` pass its input to the helper and then return both the original number and the helper’s result, in that order. The input is always smaller than `u32::MAX`.

Example for `7` gives `(7, 8)`.

Before coding, predict whether `original_and_next` can still use its input variable after passing it to `next_number`. What might change if both parameters were `String`?

Test filter `q1_copy`

## 2. Move a string and get it back

In [`src/q2_move.rs`](src/q2_move.rs), make `mark_owned` take a `String`, append one `!` to it, and return the modified string. You can use `String::push` to append one character.

Example for `String::from("rust")` gives an owned `"rust!"`.

Before coding, predict whether a caller that passes `label` to `mark_owned(label)` can still print its original `label` binding. Which value can it print after capturing the return value?

Test filter `q2_move`

## 3. Borrow a string to read it

In [`src/q3_shared.rs`](src/q3_shared.rs), make `is_empty_label` inspect an `&str` and report whether it contains zero characters. A space counts as a character. You can use `str::is_empty`.

Examples for `""` and `" "` give `true` and `false`, respectively.

Before coding, predict whether a caller with an owned `String` can call `is_empty_label(&label)` twice and then print `label`.

Test filter `q3_shared`

## 4. Borrow a string to change it

In [`src/q4_mutable.rs`](src/q4_mutable.rs), make `mark_in_place` append one `!` to the caller’s `String` through the supplied `&mut String`. The function returns `()`.

Example for a caller with `"rust"` leaves the caller’s string holding `"rust!"`.

Before coding, predict whether the caller needs `let mut label` to pass `&mut label`. After the call, where is the changed string stored?

Test filter `q4_mutable`

## 5. Read, then change a string

In [`src/q5_borrow_order.rs`](src/q5_borrow_order.rs), make `measure_and_clear` borrow a shared `&str` view of the input string and record its byte length. Then clear the same string through the mutable reference and return the recorded length. The methods `as_str`, `len`, and `clear` are enough for this question. The test inputs are ASCII.

Example for a caller with `"rust"` returns `4` and leaves the caller’s string empty.

Before coding, predict what happens if you create the shared view, clear the string, and only then try to read the length through the view. Where should the last use of the shared view go?

Test filter `q5_borrow_order`
