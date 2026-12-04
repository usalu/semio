# Explicit repository selection

The public process accepts either `repo --repo <directory> <command>` or `repo --repo=<directory> <command>`. A relative selector resolves from the caller’s working directory and binds the physical directory before Rust runs a fast route or Go verifies a registry handoff. The explicit directory takes precedence over both repository environment hints. Build routes require their paired workspace markers in that directory. Ambient discovery still walks ancestors when the selector is absent.

The working directory is preserved. The frontend removes only the leading selector from its native argument view. The retained launcher receives the original OS arguments, verifies the selected registry binding and consumes the selector before routing. Script arguments after the filename retain their literal spelling and empty values. The native MCP after-command selector remains available, and a request combining it with the leading selector is refused.

## Verification

The shared startup cases passed the Rust entrypoint suite and the retained Go launcher suite. [`verify-repo-selector.py`](verify-repo-selector.py) passed against the fresh macOS binaries. It selected a relative Unicode checkout with a trailing space, resolved a symlink and parent traversal physically, selected the exact nested directory, verified the independently computed native session worktree digest, exercised Rust and Go MCP and selector refusals, preserved the caller directory and script operands across native and guarded Go execution, and checked a raw POSIX argument byte-for-byte together with its registry proof.
