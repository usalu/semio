# `repo cargo` output streaming

## Finding (reproduction)
`repo cargo --store=shared --configuration=prototype -- check -p semio-framework-io-ordered-json > o1.txt 2> e1.txt` (installed repo, both streams redirected, no TTY), exit 0:
- `e1.txt` (6 278 bytes) holds everything cargo printed (`Checking ...`, `Finished ...`) plus the capacity and lane lines and the start line `Run <id>: output and log are kept on this machine in <path>`. `o1.txt` is empty because `check` prints nothing on stdout. A run with `--message-format=json` filled the stdout file with the JSON messages (8 543 bytes), so stdout is streamed too.
- So the reported "redirect file gets nothing" did NOT reproduce for piped runs of the installed binary: non-terminal streams are already tee'd (`run-record` `supervise_attached`: every non-terminal stream is copied into `output.log` while it is forwarded).
- What does differ: the run record is smaller than the redirect (the record of that run, `.cache/f/runs/20261208T123446871Z-51694-h1yx8m/output.log`, held 431 bytes, the redirect 6 278): `repo cargo` runs cargo as the nested `repo tools exec ... cargo` run, whose record only gets the forwarded part. The run-record path was printed only at the START of the run.
- Where a stream IS a terminal it stays inherited (progress UIs), so the record gets nothing of it. A terminal cannot be duplicated without a pty: not changed.

## Change
`settle` of the run record (`🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🦀️.rs`) now also prints the existing, previously unused schema message `run.finished` (en / de: `Run {id} ended with exit code {code}: output and log in {path}`) on stderr, so every run that has a record ends with its path. It covers finish, failure and cancellation.
Test: `...compiler/🚪️ingress/🧪️tests/🚫️raw-cargo/🟦️.ts`, last test: a piped `repo cargo ... check` (stdio pipes) exits 0, stderr contains cargo's `Finished` line and the start line, and its last line is the `run.finished` line in en / de.

## Verified
- `repo cargo ... -- check -p semio-framework-repo-cli`: exit 0 (the changed crate compiles).
- NOT run: the new bun test, which needs the installed `repo` rebuilt with this change (`repo run repo-mcp:install`, minutes of compile), and the Rust unit tests (see below).

## Gaps
- Stream parity when stdout/stderr is a terminal (record stays empty) is unchanged.
- The record of the nested `tools exec` run holds less than the caller's redirect; a full fix needs the outer `repo cargo` to tee into the same `output.log` (not done: cargo session code is being edited by peers).
