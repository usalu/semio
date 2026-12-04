# Native Tool Inventory

The Rust `tools list` reads the authored registry, selected checkout's pin files, machine cache layout, runtime receipts, and installed executables. It follows the registry's locator order and reports the interpreter prefix and compiler suffix. Wildcard package roots retain their filesystem enumeration order so the first selected installation and attempted paths agree with the TypeScript resolver.

A standalone Rust executable produced byte-for-byte identical English and German text. All 34 parsed JSON rows matched the live TypeScript command with the ambient environment, an explicit build backend and Git override, and an empty PATH. The missing-workspace diagnostic and exit code matched the standalone Go launcher.

Eleven mounted Rust CLI tests passed, including the shared Windows, Linux, and macOS managed Wasm path vectors and the environment override test. Direct command comparisons ran on macOS.

## Pin consistency and global options

Every tool resolution in one invocation now shares one read and one JSON parse per pin file. A file replaced halfway through an inventory retains its original values for that invocation. A subsequent invocation sees the replacement. The Rust suite and an independent SQLite snapshot test cover this behavior. The native inventory accepts a leading language or worker option. All 34 public resolutions matched the TypeScript implementation in English and German.

On this Mac, 24 interleaved direct optimized runs of the JSON inventory changed from median 9.48 ms and p95 11.76 ms to median 7.91 ms and p95 9.39 ms. The sample includes process creation, tool discovery and JSON rendering. [Public oracle](verify-tool-snapshot.ts)

## December 4 — normalized machine-state routing

The installed Rust executable listed managed Python under a state directory spelled exactly like the checkout, then marked Python missing when the same state directory was spelled as the checkout followed by an unused segment and two dots. The tool resolver had its own lexical path routing; tools list and tools exec shared the mistake.

The resolver now calls the same machine-state routing function used elsewhere in the Rust CLI. The Python and native-compiler declarations are parsed on first use, so resolving unrelated commands also avoids eagerly decoding their policy. The frozen executable reproduced the original issue through public tools list. A newly compiled check using the production tool resolver, pin reader, namespace file reader and machine-state routing compared all 36 inventory rows, including selected binaries, arguments, source, pins and attempted paths. All rows agreed under both spellings and Python pointed to the existing managed executable. The independent TypeScript machine-state suite passed seven tests and 40 assertions. The integrated optimized executable still awaits host admission. [Resolver check](verify-tool-state-routing.py)
