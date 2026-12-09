# lsof descriptor guard and unrelated NFS mounts (r20)

## Cause
`assertNativeSelectedDescriptorCustodyV1` required `observation.stderr===""`. On macOS, `lsof -nP -F0pcfatn +f -- <root>`
stats every mounted filesystem; while the fleet's hard-mounted NFS store `/Volumes/semio-store` hiccuped it printed a
3-line warning ("can't stat() nfs file system ...", "Output information may be incomplete.", "assuming dev=... from
mount table") with exit 0 and a complete stdout for the guarded root. The guard treated it as incomplete, so the Nx cache
owner closed the partition and refused every later operation.

## Options checked on this Mac (lsof 4.91)
- `-w`: would hide every warning, including ones that really mean an incomplete census; completeness is no longer verifiable. Rejected.
- `-b`: makes it worse (extra "avoiding stat/readlink" stderr and a can't-stat warning for `/`). Rejected.
- `-e <fs>`: not supported by the Darwin lsof (illegal option). Unavailable.

## Fix
`lsofStderrIsUnrelatedMountWarningV1(stderr, inspectedPaths)` classifies stderr precisely. Empty stderr passes. Otherwise
stderr must be only complete 3-line blocks (header, "Output information may be incomplete.", `assuming "dev=<hex>" from
mount table`), at most 64 blocks, final newline, absolute normalized non-root mount path. A mount that equals, lies below
or lies above any guarded path (so the dedicated filesystem or `/`) still refuses, as does any other or partial stderr.
The status, signal, reason, stdout shape and own-descriptor checks are unchanged. Policy values live in the schema
(`UnrelatedMountWarningPolicy`).

Hang: the census runs through `captureOwnedCommandResultV1` with the lease control (timeout and cancellation), and the
`exact-files` selections name only paths under the repo `.cache`; the filesystem selection is the only one that walks the mount
table. A truly unresponsive hard NFS server can still block lsof inside the kernel on Darwin since neither `-b` nor `-e`
is usable; that stays bounded by the owned-command timeout and refuses (it is never accepted as complete).

## Files
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🟦️.ts` (classifier, used by the selected guard)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧬️schema/🔣️.json` (`UnrelatedMountWarningPolicy`)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🧪️tests/📥️warning/🔣️.json` (language-agnostic fixtures: stdout and stderr variants)
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/📂️descriptors/🧪️tests/📥️warning/🟦️.ts`

## Tests
Repo bun, `timeout`: 14 pass (13 fixture cases: empty, the r20 verbatim warning, two warnings, guarded/below/above/root
mounts, foreign warning, illegal option, truncated, extra line, missing newline, relative mount; plus a test that the
warning never rescues a non-zero status, timeout reason, truncated stdout or missing guard record). The existing selection
test runs unchanged. No third-party oracle exists for lsof's message text; the fixture text is the verbatim r20 stderr.
