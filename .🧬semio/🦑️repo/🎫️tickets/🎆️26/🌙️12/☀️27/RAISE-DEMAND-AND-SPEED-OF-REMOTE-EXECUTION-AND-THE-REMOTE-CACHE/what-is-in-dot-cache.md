# What lies in `~/.cache` on g1-m20 and g1-m12 (28 December, about 00:15)

Measured by the census of the mesh program (worker-readiness), formula from our code (remote-cache-exec). Agreed between both sessions.

| g1-m20 | Path | Size | How known |
|---|---|---|---|
| content store, with everything else of ours in this folder | `~/.cache/semio` | **6.5 GB** (27,420 files) | measured, counted to the end |
| of it: what the store keeps under protection | `~/.cache/semio/cas` | 2.85 GiB | from the clean-up's own line ("2916.2 MiB protected") |
| the rest of `~/.cache` | beside it, `semio-wfc` with a checkout of its own among it | **66.9 GB** | measured as a difference; the share of `semio-wfc` is likely large, not measured |
| "53.71 GiB kept" in the clean-up's output | no folder | - | a sum: store plus recorded sizes of images and other caches (`externalBytes`); corrected by `store-cap-counts-the-store-stage` |
| unit cache | holders below the checkout's `.cache`; their objects lie in the store above | not separate | - |

| g1-m12 | Size | State |
|---|---|---|
| `~/.cache` | 55.6 GB | measured |
| of it `~/.cache/semio` | not known | still counting; the store may be large there |

For comparison, `~/.cache/semio`: m18 6.2 of 8.8 GB, m01 at least 10.4 of 13.4 GB.

**Consequence for m20:** nothing to repair at the store. Only the person can say whether `~/.cache/semio-wfc` is still needed.
- Sizes of `~/.l` count shared blocks more than once: stage folders are clones; on the hub five set-aside copies held only 0.16 to 1.0 GB each of their own (lean-builds). So 26.4 GB on m20 and 16.6 GB on m18 are upper figures, not room to win.
