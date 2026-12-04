# MCP Path Collection Pages

Rust and Go expose `repo://files/page{?directory,limit,cursor}` and `repo://folders/page{?directory,limit,cursor}` via `resources/templates/list`. Request an expanded URI with `resources/read`. For example, `repo://files/page?directory=src&limit=64` reads the first page under `src`. The resource text is JSON with `version`, `directory`, `items`, and `nextCursor` while more rows are available. Pass `nextCursor` back as `cursor` with the same collection and directory. This uses the SDK's standard resource-template discovery with a continuation field in the resource document. [MCP TypeScript SDK resource templates](https://ts.sdk.modelcontextprotocol.io/v2/clients/calling)

The source-file and immediate containing-folder rows keep the established field shapes. The walker orders by path component, skips earlier subtrees on continuation, and stops after the page and one lookahead row. Default page size is 64 and the maximum is 128. Responses also obey a byte bound. Go calculates bundle identities without walking every package, and only initializes the identity index for a nonempty page. Fixed resource URIs retain their established JSON envelope.

A cursor is scoped to the physical repository root, collection and case-sensitive directory spelling. Scans are live. A path added before the last returned path appears on a new traversal. Scope validation rejects absolute paths, traversal, missing directories and symlink directory scopes. Progress notifications carry the caller's progress token when provided. Traversal checks for cancellation before descending and between candidates.

## Verification

- The official TypeScript MCP SDK compared real Rust and Go stdio processes. Six complete page chains, ten invalid URI vectors, scoped and cross-collection cursor refusals, exact row and cursor parity, existing fixed files, ordered progress notifications, cancellation and a succeeding follow-up request all passed. Ajv validated every returned page against the shared schema.
- The targeted Rust MCP test and Go production inventory test passed. The installed frontend SDK regression separately checks template discovery, reassembly, progress, and traversal refusal in the existing installed scope suite. The standalone SDK replay covered those changes on macOS.
- In one real-workspace macOS run, each of six pages returned 64 rows and 20–33 KB. Rust page one took 554 ms, with continuations in 80–110 ms. Go page one took 2.86 s, with continuations in 418–511 ms. Before the Go package-walk removal its continuations took 6.5–8.5 s.
