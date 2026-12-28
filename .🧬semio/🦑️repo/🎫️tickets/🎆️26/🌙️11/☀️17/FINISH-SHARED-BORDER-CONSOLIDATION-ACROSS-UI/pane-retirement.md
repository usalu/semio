# Pane retirement and editor scope

The shared shell now keeps staged action arguments separate even when a window or action ID contains a colon, a double colon or Unicode. Closing a pane keeps the active app tool, staged app commands and other panes’ utilities. I treated a replacement program instance as a new owner even when it reuses a window ID. I kept the internal web key opaque and changed it to an encoded pair. Native storage uses a map per window. Both still expose nested window and action records.

The web reducer, shell projection and artifact catalog refresh use the same address rules. The native shell now releases local controls on accepted close, dock removal, program replacement, unmount and spawned window retirement. A replacement spawned window starts without its predecessor’s utility. The 3D cancellation and deferred resource retirement paths remain separate from control cleanup. No migration or external runtime dependency was added.

## Evidence

- The shared pane-retirement.json fixture initially exposed three web failures. The tests cover colliding identifiers, close, program replacement and preservation of app state. The native display transfer test consumes the same fixture and checks local controls immediately after close.
- Vitest and jsdom passed 223 tests in six suites including artifact creation. The action panel and argument tests now mount a real shell scope that survives rerenders. This resolved the 29 missing-provider failures.
- Additional runs passed 212 input tests, 381 interpreter and related tests, and 259 UI tests. The isolated browser panel check passed with 12 geometry cases. These counts describe separate runs. Some runs logged React act environment, duplicate Three.js or unknown layers element warnings.
- pane-retirement-types.cjs checked all nine edited TypeScript sources in a 4,297-file program with no diagnostics. The wider areas-types.cjs run selected 1,157 sources and reported 12 errors involving utilityGroups, repeatMerges, module loading and plugin lifecycle. The wider check remains red.
- pane-retirement-parse.cjs parsed the nine changed Rust files with Tree-sitter. The repository Cargo test for semio-renderer-wgpu-shell-tests-input-1 timed out after 300 seconds. A follow-up scheduler check found no matching job, no queued jobs and no grants, leases or sandboxes for this session. Capacity headroom was negative. The parser cannot establish compilation or runtime behavior.

## Remaining scope

Full native execution, every editor and screen in the running applications, and Windows, Linux and devcontainer checks remain unverified. The broader repository goal remains open. See [input and panel geometry](input-owner.md) and [pane context](pane-context.md) for previous changes.
