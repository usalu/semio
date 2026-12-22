# Raster Rust build and test, 2026-12-21: not completed (host capacity)

## Discovered
- Workspace `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml`: 39 member crates (standards subsets, `📦️packages/🦀️rust`, host `🧰️owned` modules: pixel-pipeline, navigation, retirement-bounds).
- `🏭️bridge/Cargo.toml`: own workspace, package `semio-raster-mutation-bridge`.
- Installed targets: aarch64-apple-darwin, wasm32-unknown-unknown, wasm32-wasip2.

## Commands run
- `repo cargo check --configuration=prototype .` in the artifact workspace.
  Output: `🗑️generated/check-ws.txt`.
  Outcome: it was admitted to a lane (pa4995) but never got a capacity grant. It waited more than 90 minutes on "cargo waits for machine capacity". Other sessions held the grants (repo-mcp:install, graph-service, stage:catalog, tooling freshness checks).
- `repo capacity status`: 16 GiB host, about 4-7 GiB available, swap and compressed memory in use, memory guard warn. The warden cancels ungranted heavy processes. Later shell commands timed out from host thrashing.

## Results
No compile or test result was obtained. No source edits were made. I did not fall back to native cargo, because the warden cancels ungranted heavy processes and could OOM the host.

## Next steps
Rerun once the host is calm:
- `repo cargo check --configuration=prototype <workspace>`
- `repo cargo build --configuration=prototype --target=wasm32-wasip2 --packages=<crate,...> <workspace>`
- `repo test-rust <crate>::<module>::<test>`
- The same for `🏭️bridge`.
