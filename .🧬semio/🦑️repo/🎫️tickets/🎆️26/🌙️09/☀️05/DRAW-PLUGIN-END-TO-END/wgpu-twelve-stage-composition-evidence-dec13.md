# Twelve-Stage WGPU Candidate

The [composed candidate](🗑️generated/wgpu-twelve-stage-composed-dec13.zip) combines twelve WGPU stages across 91 paths. It extends the [nine-stage composition](wgpu-nine-stage-composition-evidence-dec13.md) with prepared raster admission, mounted raster leasing and bounded layer-record framing. The [constructor](compose-wgpu-twelve-dec13.py) verifies the four input archive digests and the exact preallocated-admission ancestor at the only newly overlapping path. It also checks that the lockfile adds a single internal dependency edge to the coordinator's exact ancestor. No other lockfile entry changed.

The constructor checked ZIP integrity, every output byte, key handoff symbols and ordering, and Rust syntax across 88 Rust paths in `20261213T045720336Z-89721-89kd78`. Candidate SHA-256 `d309c6a9c9b72b4486274a651600863646cd6e05f9898e734f39708b2c39813e`.

The [coordinator comparison](🗑️generated/wgpu-twelve-stage-composed-dec13-peer.zip) replayed 135,214 events. All 91 guards matched the coordinator view. Four paths differed locally, so the candidate uses their verified peer ancestors. No live or peer source was overwritten. Run `20261213T045737411Z-89994-wocdfu`.

The [raster transaction tests](draw-mounted-canvas-raster-transaction-dec13.md), [layer framing tests](draw-canvas-layer-record-framing-dec13.md) and [borrowed-record grammar tests](canvas-borrowed-record-grammar-dec13.md) exercised individual boundaries. The production renderer still needs the paid raster allocator and converter, the mounted typed Canvas layer producer and linked validation through GPU presentation. The candidate stays private to this ticket.

Local capacity remained memory-calm. The managed disk reported 1.4 GiB free against its 13.5 GiB hard floor and remote execution returned Unauthorized. The retired host remained untouched.
