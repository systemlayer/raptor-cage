# Repository Guidelines

## Hard restrictions

- Use Git only for read-only inspection. Never run any Git operation that writes or changes repository state, including staging, committing, amending, rebasing, merging, resetting, restoring, checking out, switching, creating or deleting branches or tags, modifying remotes or configuration, or pushing.
- Never download binaries, packages, extensions, scripts, dependencies, or type definitions from the internet. This applies to every ecosystem, including indirect downloads by package managers, installers, and other tools.
- Never download source code from the internet to build a binary or runtime, including Node.js or Python.
- Read-only consultation of online source code and documentation is allowed, including source code and documentation for packages, extensions, and scripts.
- Install or retain locally available packages, dependencies, or type definitions only when the user explicitly requests it. A request to implement, run, or test something does not implicitly authorize dependency downloads. Explicit permission does not override the download prohibitions above.
- If a required runtime is unavailable, report the missing requirement. Do not work around it by downloading or compiling a runtime, or by writing a custom runtime or test runner.

## Code formatting

- Functions shorter than 30 lines must not contain blank lines.
- Do not put blank lines between `use` imports.

## Error handling

- For fallible backend work, prefer `anyhow::Result<T>` and add useful context with `.context(...)`. Always qualify the result type as `anyhow::Result`.
- Handle recoverable runtime errors explicitly. Reserve `unwrap` and `expect` for app bootstrap invariants, unrecoverable failures, unreachable states, and programming bugs.
- Start `expect` messages with lowercase, preserve conventional capitalization for technical terms and identifiers, and omit trailing punctuation. State the invariant that makes success certain, preferably with "should" (for example, `expect("output directory should exist after setup")`); do not merely restate the failed operation (such as `expect("failed to open output directory")`).

## User-facing output

- Send program results and output intended for scripts to stdout (`println!` or `print!`). Send diagnostics and errors to stderr (`eprintln!` or `eprint!`).
- Treat internal state, timing, fallbacks, retries, process IDs, cleanup, and troubleshooting details as diagnostics unless they are part of the program's expected output.
- Use normal sentence capitalization and punctuation for user-facing prose. Start error messages and `.context(...)` text with lowercase and omit trailing punctuation so chained errors read naturally. Preserve conventional capitalization for technical terms and identifiers, such as `UTF-8`, `HTTP`, `JSON`, and `I/O`.
- Write numbers directly next to abbreviated units (for example, `2.34s` and `100ms`).

## Code organization

- Prefer declaring constants at the top level of a file.
- Give top-level declarations 1-3 lines of triple-slash documentation explaining their purpose.
- Prefer placing declarations before their first use.
- Keep related code close together in the same file.

## Git safety

- Never execute `git push` commands under any circumstances.
- Never perform Git write operations. Do not stage or commit changes, modify branches, tags, refs, the index, or repository configuration, or run any command that mutates Git state.
