# Superseded private compiled outputs

Read-only current sample; no deletion. Host free was 2,725,048,320 bytes at the start; concurrent owners reported later recovery, so resample before any capacity decision. Relative to ticket `🗑️generated`, the two highest-confidence surviving duplicate executable paths from the earlier storage audit are:

| Duplicate path | Exact retained counterpart | Reported allocated bytes | SHA-256 |
| --- | --- | ---: | --- |
| `entry/sealed/279a1210177f/x86_64-pc-windows-gnullvm/debug/deps/repo-ad5d22b832d88b41.exe` | same target `debug/repo.exe` | 109,457,408 | `3390f242df70414acb39c028f03fc46b5e47e413b9644bbaebebc3c5abf5c332` |
| `entry/sealed/20fd458c9685/aarch64-unknown-linux-musl/debug/deps/repo-eb52d607c4cb9ab1` | same target `debug/repo` | 102,965,248 | `0a40227532ab19e7bcc32a1b693b02285bfcdc7c6b660f2cfc076f11f43d9399` |

Fresh full-byte hashes matched each counterpart; both duplicate paths reported link count one, and neither appeared open in individual `lsof` at the observation. Their combined reported allocation is 212,422,656 bytes. These are superseded debug link outputs, not the frozen release subjects; retain the counterpart, receipts and all other artifacts. APFS clones can share extents even at link count one, so this is not a guarantee of uniquely reclaimable bytes. Obtain final owner/lease clearance at the time of any retirement. Three other previously noted duplicate candidates or counterparts no longer exist and are not counted.

Do not treat the larger shared `entry/debug/incremental` as idle: Entry reports the sole Stage+Nx relink is queued against that warm profile and asks to preserve fingerprint-linked incremental groups. Buildhelp reports its Linux `verified-cargo/d9e141d39b532ff6` is the intended next matched release reuse, even though no compilation is currently planned; retiring it would be an explicit cold-rebuild trade rather than superseded output. Entry reports the old Windows eaa target already retired under its lock, with current/frozen 48d and PE witnesses retained. Mounted images and live source/cargo stores remain outside this candidate set. No larger uniquely reclaimable and owner-cleared private compiled output was established by this bounded pass.
