# Draw Fleet Verification

- At 03:20 UTC, `repo fleet run --on any --memory=4096 --headroom=4096 --seconds=1800 cargo build --configuration=prototype --target=wasm32-wasip2 --packages=semio-hub-draw-component --output=<ticket generated> 🌎️hub` exited 2 before dispatch because local replica cut was stale. The replica remained active and refreshed naturally; no handover was performed.
- The same command was retried against the fresh cut as run `20261220T032112493Z-918-nvxcu5`; it remains pending without evidence of worker admission. Fleet queues show local capacity query waiting behind older capacity requests.
- `repo fleet run --on any --memory=3072 --headroom=3072 --seconds=1800 cargo check '✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing' --lib` exited 2: no worker had the scheduler's required 6144 MB, highest was 2135 MB. No compiler ran.
- Capacity blocker: g1-m10-552.
- The retried WASI run ultimately exited 2: scheduler pinned g1-m11 and excluded it by headroom; no artifact returned.
