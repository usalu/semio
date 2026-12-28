# Next time `.cargo/config.toml` changes

The whole file is an input of the native build: any change in it makes every machine build everything native anew. So these wait and go in together with a change that has to be made anyway. Agreed with the main session, 28 December 2026.

| What | Why | Before it goes in |
|---|---|---|
| `codegen-units = 64` at `[profile.dev.package.semio-os-mcp-plugin-runtime]` | perhaps 20 to 40 % less memory for the 9 GB crate; a guess | measured in the turn after the morning's landings; not needed if the decoder has left the crate by then |
| `jobs` in `[build]` | fewer compilers side by side on small Macs | see the reason it was withdrawn; still wanted only if the gate does not already limit it |

Better in the long run: only the parts of this file that change what is built should be an input, not its comments and limits (see `binary-1-conditions.md`).
