# 📥️ What `repo` may download by itself

CLAUDE.md asks for zero-touch setup, so this is the behaviour of the product (not the permission of the agents working on this ticket, who download nothing):

1. **Locked and verified** (named with hash in a lock file or the tool registry of this repository): fetched automatically when a command that builds, tests or runs needs it. Visible first: what, from where, size, in both languages; cancellable; a wrong hash is an error.
2. **Read-only commands and plans** never download and never install; they say what is missing.
3. **Everything else** (floating versions such as `bun x name`, packages of the operating system, debuggers) only after a person confirms, naming file, source and size.
4. **Offline switch** `SEMIO_REPO_DOWNLOADS=off` (and `repo --offline`): nothing is fetched; the command refuses at once and lists what is missing. Agents and tests that may not download set it.
5. Nothing is fetched for a tool that is not used: Nx only for `--tool=nx`.
