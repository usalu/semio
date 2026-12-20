# Draw Native Runtime Discovery

- Native drawing artifact: `✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/📦️packages/🦀️rust` (`@semio-tech/draw-drawing-rs`). It owns graph generation, native coverage, check, build and test targets.
- `repo show projects --json --graph-policy=current` exited 1: the sealed Rust partition image is missing on this machine. Reported blocker g1-m10-545.
- `repo run @semio-tech/draw-drawing-rs:check` with live source did not return after more than two minutes and was cancelled.
- Direct `repo ./📜️script.ts check` from the package exited 1: `Script provider designation required in SEMIO_SCRIPT_PROVIDERS`; execution requires the repository task runner to issue the provider designation.

- `repo cargo --store=shared --configuration=prototype -- check --manifest-path <drawing workspace Cargo.toml> -p semio-s-artifact-draw-drawing --lib` admitted, regenerated the Draw graph, and queued for 1920 MB local capacity (run `20261220T012017806Z-70500-i2sa5p`).
- Fleet cargo check on `g1-m17` exited 2, physical headroom 6027 of required 6144 MB; `g1-m20` exited 2, no ready checkout candidate (working).
- Parallel native test was cancelled before admission, exit 130.
- Fleet `--on any` check exited 2: no ready worker has 6144 MB scheduler room. Local check remained queued for 153 seconds; capacity reported the host could provide at most 1332 MB even after other admitted runs ended versus 1920 MB required. Cancelled, exit 130. Compilation and tests remain unverified.
- `SEMIO_HOST_CAPACITY=off repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --manifest-path '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml' -p semio-s-artifact-draw-drawing --lib -j1` exited 2: Cargo ingress rejects disabled exact capacity reservation.
- `repo fleet run --on any --memory=3072 --headroom=3072 cargo check '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing' --lib` exited 2: g1-m17 queue-timeout.
- Retried local check without override, with explicit single job; required memory is 1136 MB and the check is queued.
- `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check --manifest-path '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/Cargo.toml' -p semio-s-artifact-draw-drawing --lib -j1` waited 64s; 1136 MB needed versus 457 MB possible even after admitted work ends. Cancelled exit 130.
- `repo ./📜️script.ts graph-wire-check` from the native package exited 1: missing `SEMIO_SCRIPT_PROVIDERS`; the package router requires an issued provider before dispatch.
