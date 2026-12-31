# Solid exchange cut preflight

2026-12-30: The live topology module declares `#[path = "📦️solid-exchange/🦀️.rs"] pub mod solid_exchange;`. The referenced file exists, as do its declared `glb.rs`, `sphere.rs`, `box.rs`, `decode.rs`, and `tests.rs` siblings. Preserve the exact emoji, variation selectors, hyphen, and filename in any captured cut; a similarly named folder is not equivalent.

`repo limits '🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🕸️topology/🦀️.rs' --language=en --json` exited 0 with no findings, checking live `#[path]` resolution without compiling. Run it against the declaring file within the actual captured tree to establish that cut’s resolution; a live pass does not prove a prior snapshot contains the file. Presence and limits do not prove Rust syntax, API compatibility, or a successful release build. A rustfmt syntax check was cancelled while waiting for host capacity.

At the fleet observation, 15 workers were busy, 2 nominally free, 65 actions queued and 3 running. g1-m12 was receive-only/unsealed and awake unreported; g1-m01 had no remote execution status. All reporting remote execution workers were busy or refusing headroom, so nominally free host status alone is not evidence of usable remote capacity. The local sealed graph partition was missing.

The two supplied rerun IDs were still recorded as running and unverified at inspection. No production files were changed and no new scheduled jobs were started.
