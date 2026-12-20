# Rust catalog retry

The previous ticket records the native XLSX workspace passing after the central diff owner fix. The hub `editor_catalog` and `editor_catalog_stdio_office` integration tests remained unverified because the previous admitted run refused the PDF compiler unit for insufficient parent memory.

A fresh retry uses `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --manifest-path '🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/Cargo.toml' --test editor_catalog --test editor_catalog_stdio_office`. At the first minute it remained in ingress without a child compiler. No result or test verdict is available yet.

The retry was cancelled after more than two minutes without a child compiler or a verdict; blocker `g1-m11-300` records the ingress delay. No tests were judged in this retry.

## Admission diagnosis and narrow retry

`repo capacity status` showed the targeted `central_diff_owner` test queued for 3094 MiB behind earlier requests, with host available memory dropping to 3947 MiB and a 3276 MiB floor plus existing reservations. A fleet-eligible `cargo check -p semio-s-artifact-stdio-xlsx --tests` was also submitted. A direct `repo fleet run --on g1-m21 cargo check` was refused because the worker had no ready checkout. `--on any` was refused because the scheduler requires 6144 MiB room and its best eligible worker had under 2 GiB; `--memory=1536` did not lower this minimum. These refusals do not judge source correctness.

Both the targeted central owner test and the fleet-eligible compile check timed out at the MCP's 300-second limit while awaiting admission, without judging tests or code. A separate exact `repo test-rust` request likewise entered the Cargo admission queue. The generated hub office law source includes base, strict and transitional XLSX editor and SQLite snapshot cases; the recorded six-pass result predates this retry.
