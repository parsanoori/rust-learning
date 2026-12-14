# Rust learning roadmap

The [project README](README.md) lists the exercises you’ve completed and explains how to run their tests. This roadmap builds on that work. Check off a stage when you can solve its practice tasks and explain the Rust choices you made.

## Starting point

You’ve practiced bindings, loops, functions, tuples, structs, recursion, and matching on the result of parsing. You’ve also used `Vec` to collect parsed input and borrowed data in two ways. [`three_circles`](three_circles/src/main.rs#L59) borrows a `Point` across several calls, and [`good_string`](good_string/src/main.rs#L23) uses `&mut String` to read input and `&str` to inspect it.

Start by predicting which bindings are in scope, which can be changed, and which values you can use after a function call. Use `u32` and `String` to see where your expectations differ. The compiler exercises in the first quest let you check those predictions before writing the program.

## Roadmap

- [ ] **1. Scope, mutability, moves, and borrows.** Start with [Line Analyzer](line_analyzer/README.md). Predict what compiles, then write a program that owns its input, passes a borrowed view to a read-only function, and uses the original value afterward. In follow-up quests, move a `String` into a collection, compare `Copy` with explicit `clone()`, and modify a record through `&mut`. You’re ready to continue when you can explain which caller values remain usable after a call and why.
- [ ] **2. Model data and handle bad input.** Revisit the [fraction calculator](fractions_caclulator/README.md). Give a `Fraction` struct methods, model operations with an `enum`, and return a `Result` for malformed input, zero denominators, and division by zero. Add a lookup that returns `Option` and practice propagating errors with `?`. Test cases cover each successful operation and each failure the program reports.
- [ ] **3. Collections and iteration.** Turn the line analyzer into a word-frequency tool. Store tokens in a `Vec`, track counts with `HashMap`, and use `HashSet` for exclusions. Write a loop first, then express the same behavior with iterators and closures. Predict whether `iter()`, `iter_mut()`, and `into_iter()` yield shared references, mutable references, or values. Test duplicates, empty input, and tie ordering.
- [ ] **4. Lifetimes and borrowed output.** Write a search function that returns a line borrowed from its input. Extend it to accept both a query and a document, then store a borrowed match in a struct. Explain which input the returned reference comes from, when lifetime elision applies, and why a reference to a local `String` cannot escape. Test normal searches and use compiler checks for invalid references.
- [ ] **5. Traits, generics, and crate structure.** Grow the search tool into a small command-line project with a reusable library. Accept a generic `BufRead` input, add `Display` for a custom error, and use trait bounds to express what the library needs. Practice module visibility, public APIs, documentation tests, and integration tests. Run the same search through an in-memory reader and a file.
- [ ] **6. Data layout and shared ownership.** Build an expression tree with `Box`, then build a small graph that gives you a reason to use `Rc`, `Weak`, and `RefCell`. Trace allocations and when values are dropped. Test evaluation, shared updates, and what happens when the last strong reference is dropped.
- [ ] **7. Concurrency and async I/O.** Build a parallel file indexer with threads and channels. Use `Arc` and a lock only where the design calls for shared state, and explain the `Send` and `Sync` requirements. Then build a small async service and test multiple clients, cancellation, and shutdown.
- [ ] **8. Performance and lower-level Rust.** Profile the indexer with a reproducible workload. Compare allocation and copying costs, inspect data layout, and document the invariants behind a small isolated `unsafe` exercise. Add a declarative macro for a repetitive pattern and table-driven tests for its expansion’s behavior.

## How to practice

Write down your prediction before running a compiler exercise. If it differs from the compiler’s result, identify the value, its owner, and the precise expression where the error occurs. For programming quests, work from the statement and run the tests through `./run_tests.sh <quest>` for stdin/stdout exercises or `cargo test` for library exercises. The first quest has a statement and tests ready to use. The later stages describe the work to build on it.
