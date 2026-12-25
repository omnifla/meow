# Working in this repo

Builds are the slow part. A cold desktop build compiles about 120 crates, and several agents often share one machine.

- Run one `cargo` command at a time. Don't start `test` and `clippy` side by side.
- Use the checkout's own `target/`. A new `CARGO_TARGET_DIR` compiles every dependency again.
- Put throwaway repro tests in `tests/` and delete them afterwards. A separate scratch crate compiles every dependency again.
- A new git worktree also starts from nothing. Make one only to change code in parallel.
- Use `cargo check` while editing. Run `just test` and `just check` once, before you commit.
- If you start subagents, have them read code and report back. One agent does the building.
