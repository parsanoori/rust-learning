#!/usr/bin/env bash

dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)" || exit 1
cd "$dir" || exit 1
cargo build --release --quiet --target-dir target || exit 1

actual="$(mktemp)" || exit 1
trap 'rm -f -- "$actual"' EXIT

passed=0
total=0
for input in in/input*.txt; do
    case_number="${input#in/input}"
    case_number="${case_number%.txt}"
    expected="out/output${case_number}.txt"
    total=$((total + 1))

    if ! timeout 1 target/release/line_analyzer < "$input" > "$actual"; then
        echo "FAIL test $case_number (program exited unsuccessfully)"
    elif diff -u "$expected" "$actual"; then
        passed=$((passed + 1))
    else
        echo "FAIL test $case_number (output differs)"
    fi
done

echo "line_analyzer: $passed/$total passed"
[ "$passed" -eq "$total" ]
