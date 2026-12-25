# 🌐️ Static build for layout.semio-tech.com

Target: `/Users/ueli/Documents/layout.semio-tech.com` (git, branch `⛳wip`, holds `CNAME` and `README.md`). The user commits and deploys.

## Route
`repo run semio-hub-layout-component:build-layout-site --configuration=release`; output `.cache/b/p/m/vite/release/782893b4e15ce45f/out`.
The target belongs to the component crate, not to `@semio-tech/layout-plugin`. Its task graph has not loaded yet, nothing is built.

## State on 24 December 2026, 09:55
- `📋️build-owners.json`: 40 rows removed whose folder is gone and that no `Cargo.toml` names; `verify build-owners sync` passes.
- `🤝️runtime-exec/🔗️binding/🟦️.ts` fetched from g1-m01.
- Missing here, imported by files that arrived at 09:00: `🧑‍💻dev/🌐️site/🟦️.ts` and `🧱️elements/🧭️SiteNavigation/🟦️.tsx`. They block the site build. Author unknown.
- Rust tests: the run of 07:39 stopped at 08:54 on `semio-s-artifact-forms-forms-diff` (since corrected by its owners); no test has executed. Lane `p425f5` was deleted by mistake afterwards, so the next run compiles everything.

## Blocker
The store server 192.168.178.70 answers ping but refuses NFS (2049). `/Volumes/semio-store` hangs, so sync, mesh and every `repo` command wait without limit.
Cause in our code: `🛰️ensure/🦀️.rs` `ensure()` calls `is_file()` on the roster in the store directly. It needs the bounded read of `📁️filesystem/🔌️store-gate` (`read_bounded`). Not changed yet, because it cannot be compiled or tested while the server is down.
