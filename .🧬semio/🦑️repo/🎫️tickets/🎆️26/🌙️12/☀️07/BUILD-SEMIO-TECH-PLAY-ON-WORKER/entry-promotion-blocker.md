# Entry Promotion Blocker

## Symptom
Promoting the live tree to a sealed snapshot of `🚪️entry/🟦️.ts` failed fleet-wide with
`(capture):0:0 ENOENT: lstat '<root>/🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧹️disk-watermark'`.
Every `repo` command then ran a stale snapshot; `repo-mcp:install` exited 75. Other entries (`🚪️current`, `🩺️preflight`, ...) promoted fine.

## Root cause
Not a memo, not a `@see` link, not a schema `$ref`. A real wrong relative import:
`📚️library/🏗️build/⌨️command/🏃️invocation/🟦️.ts` (line 16, edited 06:07 PST) had
`await import("../../../../../../../🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧹️disk-watermark/🟦️.ts")`,
which resolves to `🧰️framework/🔨️modules/...` (does not exist). The module lives under
`📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/`. The entry closure follows literal dynamic imports, so the
authorizer capture (`⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers`, `readLiveNxAuthorizerSourceV1`) lstat'd the ancestors of the missing file and
failed on the first absent directory. The `try{}` around the runtime import does not make it lenient for the capture.
The memo (`~/Library/Caches/semio-repo/source-memo`) was only a carrier: replay already treats a vanished path as "no memo" and rescans.

## Fix
- `invocation/🟦️.ts`: import now `../../🌡️host-capacity/🧹️disk-watermark/🟦️.ts`.
- Wrong `@see` links corrected: `🛤️lanes/🦀️.rs:896` (`../../../../🏗️build/🌡️host-capacity/...`) and `🛤️session/🦀️.rs:336` (`../../../🌡️host-capacity/...`).
- Fixture rule in `🧪️tests/🧊️memo/🟦️.ts`: a closure file that vanishes together with its import is served by a fresh capture, never the stale memo; an import of a vanished file rejects with ENOENT on both the plain and the memo path and is never served from the memo.

## Verification
`repo leases` run log: "Promoted the sealed snapshot 387bb795321b of 🚪️entry/🟦️.ts: 4124 files".

## Follow-up
The refusal says `(capture):0:0` without naming the importer; naming importer and specifier would have found this in minutes.
