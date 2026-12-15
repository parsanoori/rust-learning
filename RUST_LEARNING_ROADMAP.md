# Rust learning roadmap

The [project README](README.md) lists the exercises you’ve completed and explains how to run their tests. This roadmap builds on that work. Check off a stage when you can solve its practice tasks and explain the Rust choices you made.

## Starting point

You’ve practiced bindings, loops, functions, tuples, structs, recursion, and matching on the result of parsing. You’ve also used `Vec` to collect parsed input and borrowed data in two ways. [`three_circles`](three_circles/src/main.rs#L59) borrows a `Point` across several calls, and [`good_string`](good_string/src/main.rs#L23) uses `&mut String` to read input and `&str` to inspect it.

Start with one function call at a time. In your [Line Analyzer attempt](line_analyzer/src/main.rs), `get_counts(s)` passes a `String` by value and the last `println!` tries to use `s` again. The five warm-ups give you smaller versions of that situation, with a separate test for each behavior and no stdin parsing or output formatting.

## Ownership and borrowing warm-ups

Work through the [five questions](ownership_basics/README.md) in order. For each one, predict what the caller can do with its value after the call, then implement the function and run its tests.

- [ ] [1. Copy an integer](ownership_basics/README.md#1-copy-an-integer). Pass a `u32` to a helper, then use the original number again.
- [ ] [2. Move a string and get it back](ownership_basics/README.md#2-move-a-string-and-get-it-back). Give a function ownership of a `String`, change it, and return it to the caller.
- [ ] [3. Borrow a string to read it](ownership_basics/README.md#3-borrow-a-string-to-read-it). Pass `&str` to a function and use the caller’s `String` again afterward.
- [ ] [4. Borrow a string to change it](ownership_basics/README.md#4-borrow-a-string-to-change-it). Pass `&mut String` to a function and see the change back in the caller.
- [ ] [5. Read, then change a string](ownership_basics/README.md#5-read-then-change-a-string). Use a shared view to count bytes, then clear the string once you’re done reading through the view.

Return to [Line Analyzer](line_analyzer/README.md) when you can explain what the caller keeps in each question and when a shared borrow stops being used. Start by focusing on the function call and the final use of the string. Then check the counts and input formatting against the fixtures.

Continue with [Ownership and borrowing challenges](ownership_challenges/README.md) to practice moving values out of collections, returning references with precise lifetimes, and managing exclusive access across calls.

## Roadmap

- [ ] **1. Scope, mutability, moves, and borrows.** Finish the five warm-ups, then apply the same rules in Line Analyzer. In follow-up quests, move a `String` into a collection, compare `Copy` with explicit `clone()`, and modify a record through `&mut`.
- [ ] **2. Model data and handle bad input.** Revisit the [fraction calculator](fractions_caclulator/README.md). Give a `Fraction` struct methods, model operations with an `enum`, and return a `Result` for malformed input, zero denominators, and division by zero. Add a lookup that returns `Option` and practice propagating errors with `?`. Test cases cover each successful operation and each failure the program reports.
- [ ] **3. Collections and iteration.** Turn the line analyzer into a word-frequency tool. Store tokens in a `Vec`, track counts with `HashMap`, and use `HashSet` for exclusions. Write a loop first, then express the same behavior with iterators and closures. Predict whether `iter()`, `iter_mut()`, and `into_iter()` yield shared references, mutable references, or values. Test duplicates, empty input, and tie ordering.
- [ ] **4. Lifetimes and borrowed output.** Write a search function that returns a line borrowed from its input. Extend it to accept both a query and a document, then store a borrowed match in a struct. Explain which input the returned reference comes from, when lifetime elision applies, and why a reference to a local `String` cannot escape. Test normal searches and use compiler checks for invalid references.
- [ ] **5. Traits, generics, and crate structure.** Grow the search tool into a small command-line project with a reusable library. Accept a generic `BufRead` input, add `Display` for a custom error, and use trait bounds to express what the library needs. Practice module visibility, public APIs, documentation tests, and integration tests. Run the same search through an in-memory reader and a file.
- [ ] **6. Data layout and shared ownership.** Build an expression tree with `Box`, then build a small graph that gives you a reason to use `Rc`, `Weak`, and `RefCell`. Trace allocations and when values are dropped. Test evaluation, shared updates, and what happens when the last strong reference is dropped.
- [ ] **7. Concurrency and async I/O.** Build a parallel file indexer with threads and channels. Use `Arc` and a lock only where the design calls for shared state, and explain the `Send` and `Sync` requirements. Then build a small async service and test multiple clients, cancellation, and shutdown.
- [ ] **8. Performance and lower-level Rust.** Profile the indexer with a reproducible workload. Compare allocation and copying costs, inspect data layout, and document the invariants behind a small isolated `unsafe` exercise. Add a declarative macro for a repetitive pattern and table-driven tests for its expansion’s behavior.

## How to practice

Write down your prediction before running a compiler exercise. If it differs from the compiler’s result, identify the value, its owner, and the precise expression where the error occurs. Run `./run_tests.sh <quest>` for stdin/stdout exercises. For the warm-ups, start with `cargo test --manifest-path ownership_basics/Cargo.toml q1_copy` and use the filter listed with each question as you move through them.
