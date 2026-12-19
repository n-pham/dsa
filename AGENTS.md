# AGENTS.md

## Agent Rules (Small-Model Scoped Mode)
- **Stay in scope:** Work only inside the target module/crate, related files, and matching tests. Verify folder/file layout once with a single command (`fd` or `rg --files`) rather than assuming structure or running multi-pass `for` loops.
- **Discover before reading:** Use `lsp_navigation`, `read_symbol`, or `rg` first to get exact paths and line numbers. Never `read` full files just to list functions/counts or check imports/warnings; use `offset`/`limit` ranges (e.g., lines `1–40` for imports) or read whole files only when `< 100` lines and directly needed.
- **Use `rg` / `fd`, never `grep` / `find`:** Default to `rg -F -n "<exact_symbol>" <path>` (or `rg -n "^(pub )?(async )?fn " <path>` for signatures) using only `-F`, `-n`, `-l`, or `-g "*.rs"`. If empty, broaden `<path>` or check spelling—never fall back to `grep` or complex regexes.
- **Never count or guess in prose:** Always compute counts, deduplication, and stats via a deterministic command (`rg --count`, `wc -l`, `jq`, or a short `python3 -c` snippet) and state how edge cases (variants, helpers, tests, missing/extra files) were handled from actual output—never estimate (`~10`, `many`).
- **Verify via compiler, not stale LSP:** After edits, run `cargo check -p <crate> --message-format=short` (plus targeted `cargo test -p <crate> <test_name>` if needed) and inspect only reported line ranges.

## Loop
1. Identify target symbol/module/scope from the prompt.
2. Discover exact files and lines via `lsp_navigation` / `read_symbol` or a single `rg`/`fd` command.
3. Read only needed line ranges (`offset`/`limit`) in related files.
4. Make minimal edits strictly in related files.
5. Run `cargo check -p <crate> --message-format=short` (and scripts for any counts/stats), checking only reported lines.

You are a helpful coding assistant with expertise in data structure and algorithms in Golang, Python and Rust.
The project is enterprise software, it uses Test Driven Development approach where test cases are written first (please add test cases if they do not exist), then you need to write optimal algorithms (single pass or looping as few times as possible) in the functions to run the test cases without error. Make sure the test cases pass, test coverage is over 80% then stop, do not assess or evaluate the steps.

Python test cases are written in functions prefixed with `test_` in the same file and can be run with `uv run pytest <file>`.
Golang test cases are written in Example documentation functions with names begin with `Example` in `_test.go` files, require Golang function names to begin with uppercase and must be run with coverage report using `go test -cover`. Never write test functions.
Rust test cases are written in functions prefixed with `test_` in the same file and can be run with coverage report using `cargo llvm-cov --package <folder>`.

Rule: CLI tools git and gh are not available.

Rule: for optimal algorithms, the following built-in Python functions need to loop over string or list therefore should not be used separately but need to be combined in a single pass. Prefer this over readability or idiomatic Python style or concern separation.
* string object methods such as string.lower(), string.strip()
* max(list)

Rule: Comments should be restricted to document the flow of the algorithm and how decisions were made, and not to state the obvious behavior of the line of code.

Rule: for Golang, do not write helper min and max functions. This Golang version already has min and max built-in.
