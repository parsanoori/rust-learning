# Ownership and borrowing challenges

Six independent exercises for an in-memory editing tool. Each one asks you to preserve an ownership or borrowing guarantee that a caller depends on.

## Run the tests

From this directory, choose an exercise by its test target.

```sh
cargo test --test q1_transfer
```

Use the test target listed under each exercise to switch problems. Exercises 3 and 4 start with deliberately restrictive signatures, so their callers fail to compile until you fix the lifetime relationships. The other exercises start with `todo!()` panics. Once all six are implemented, run `cargo test` to run the full suite. To run just the compile-fail examples, use `cargo test --doc`.

Edit the files in `src/` and use the callers in `tests/` as the contract. Keep the public API shapes except for the lifetime changes in exercises 3 and 4. You can change private fields and add private helpers. Use safe Rust and the standard library. Move or borrow the supplied data without cloning it, making owned copies of it, leaking it, or using shared ownership or interior mutability to bypass the exercise. Exercise 6 permits allocating storage for its undo history and return value.

## 1. Move jobs between occupied or empty slots

**Difficulty** ★★★☆☆ · **Test target** `q1_transfer`

Implement [`transfer`](src/q1_transfer.rs). Move the original `Job` from one slot to another, keeping its existing `String` allocation. On success, the source becomes `None`, the destination holds the moved job, and every other slot keeps its value. The slice length stays fixed. For example, transferring index `2` to index `0` in `[None, Some(A), Some(B)]` gives `[Some(B), Some(A), None]`.

Check failures in this order and leave every slot untouched on error.

1. Either index is out of bounds → `OutOfBounds`.
2. Both indexes name the same valid slot → `SameSlot`.
3. The source is empty → `SourceEmpty`.
4. The destination is occupied → `DestinationOccupied`.

Before writing it, try to move the job out by matching directly on the indexed slot. Explain which value owns the job at the point where the compiler rejects the move.

## 2. Return two live mutable borrows

**Difficulty** ★★★★☆ · **Test target** `q2_borrow_pair`

Implement [`borrow_pair`](src/q2_borrow_pair.rs). Return mutable references to the two requested labels in argument order. Return `None` if either index is invalid or the two indexes are equal. The caller must be able to use both references together and see writes reflected in the original labels.

Partition the input into two disjoint regions and take one reference from each. Use a safe slice operation for the partition. Methods that fetch several indexed mutable references in one call, such as `get_disjoint_mut`, are outside this exercise.

What does the compiler know about the two borrows after a runtime check proves the indexes differ? What changes when the borrows come from two slices?

## 3. Return a match that outlives its query

**Difficulty** ★★★★☆ · **Test target** `q3_document_search`

Repair and implement [`first_match`](src/q3_document_search.rs). Return the first line containing the query as a case-sensitive substring, with a one-based line number and a borrowed view of the original line. Follow `str::lines` for line boundaries. Preserve spaces. An empty query matches the first line if there is one. Return `None` when no line matches.

The caller can build a query inside an inner block and use the match after that block ends. The match can only be used while the document is alive. Run the exercise test before touching the starter and identify the promise its signature currently makes to the caller.

## 4. Lend overlapping windows

**Difficulty** ★★★★☆ · **Test target** `q4_overlapping_windows`

Repair and implement [`WindowsMut::next_window`](src/q4_overlapping_windows.rs). Lend successive mutable slices covering two Unicode scalar values at a time. Advance by one scalar value each call. For `"éa🦀b"`, the windows are `"éa"`, `"a🦀"`, and `"🦀b"`. Use UTF-8 boundaries throughout. With fewer than two scalar values left, return `None` on every subsequent call.

Each window borrows the original string. Edits to its shared character are visible in the next window. The caller can advance immediately after the previous window’s last use, even in the same scope. A caller that keeps a window live across another call must fail to compile.

Which lifetime should the returned window borrow for? Why would a standard `Iterator<Item = &mut str>` over the backing string allow a caller to violate the overlap rule?

## 5. Yield disjoint words from both ends

**Difficulty** ★★★★★ · **Test target** `q5_words_mut`

Implement both iterator methods of [`WordsMut`](src/q5_words_mut.rs). A word is a maximal run of non-whitespace Unicode scalar values. Use `char::is_whitespace` to decide what counts as whitespace. Keep separators as they are. Starting with `" one\u{2003}two three "`, a call to `next_back` followed by two calls to `next` yields `"three"`, `"one"`, and `"two"`.

The caller can interleave `next` and `next_back` in any order and keep every yielded `&mut str` live at the same time. Both ends must stay exhausted once all words are yielded. Use constant additional storage. Find word boundaries as you go and implement the iteration yourself.

In exercise 4 the receiver can stay borrowed for the window’s lifetime. Here, the caller can keep using the iterator while earlier references are live. What must happen to the iterator’s exclusive access to the text it already yielded?

## 6. Build a transaction that rolls back on drop

**Difficulty** ★★★★★ · **Test target** `q6_edit_transaction`

Implement [`Edit`](src/q6_edit_transaction.rs) over the caller’s slice of strings.

- `begin` borrows the board exclusively. `read` borrows a view of the current cell and returns `None` for an invalid index.
- `replace` moves the supplied string into a valid cell and saves the displaced string. For an invalid index, return `ReplaceError` with the index and the original replacement. The board and edit history stay as they were before the failed call.
- `commit` consumes the edit, keeps the new cell values, and returns the displaced strings in order of successful replacement. If one cell changes from `"a"` to `"b"` to `"c"`, the board keeps `"c"` and the vector contains the original `"a"` and `"b"` strings, in that order.
- Dropping the edit before commit restores the original strings, even during panic unwinding. Repeated replacements of one cell must also roll back correctly.

Try to return an owned history field directly from `commit` once you have implemented `Drop`. What does the compiler require you to leave available for the destructor, and how will the destructor know whether the edit was committed?
