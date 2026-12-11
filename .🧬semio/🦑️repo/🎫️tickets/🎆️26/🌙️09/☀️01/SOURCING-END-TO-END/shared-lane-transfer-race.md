# Shared-lane transfer race: "Current physical bytes changed before transfer" (2026-12-08)

Evidence: `🗑️generated/cutr-1.log` (line 65856), run report `.cache/b/r/m/components/runs/wbICk7C/r/report.md` ("Execution failure"), lane `.cache/b/r/m/u/l/pb67c26/.../semio-framework-value-derive/157f95a11688dcf8/out`, `.cache/b/r/m/u/x/g.jsonl`.

## What the evidence shows

1. Throw sites: `CurrentPhysicalFilesV1.recheck` (`filesystem/observation/current`) and `recheckStagedArtifacts` (`native-build`). Both compare sha256 and byte length, and both already accept a rewrite with identical bytes (identity change alone only triggers a rehash). So the reader (option b) is already in place; the refusal means the digest differed from the claim taken earlier in the 31 min run. I could not recover the claimed digest (the log of the unit events keeps only the last ~10 min), so I do not claim which bytes differed.
2. The writer churn is proven. `g.jsonl` shows the derive unit (key 3c7f5f38) restored as a cache "hit" by four separate cargo runs of the shared lane within nine minutes (pids 91589 at 16:12, 1546 at 16:18, 4891 at 16:19, 7507 at 16:21). Each `restoreUnitV1` wrote a fresh copy next to the output and renamed it over the destination: new inode and new mtime every time, even when the destination already held the identical bytes (dylib 157f... and the canonical `-baabe...` name are one inode from 16:21, the 16:11 `.cargo-name.tmp` copy has the same sha256 and a different inode). Any reader that claimed the file before, or any restore of different bytes between two builds, sits on a file that is swapped under it.
3. Leaked `.cargo-name.tmp` files are a real bug (option c): `renameSync(tmp, target)` where both are hard links of one file is a POSIX no-op that keeps the source name, so every relink of an already named output left a temporary (the `.semio-iface.<pid>-<rand>.cargo-name.tmp` files with link count 6). The old unit's inode also stayed pinned by the 16:11 dylib temporary.

## Invariant chosen

Publication into a shared lane is idempotent: a file that already holds the bytes a publisher would write is kept (same inode, same hard links) and only its time is refreshed in place, so Cargo still sees a fresh output. Only real content differences replace a file, and those remain the reader's refusal and restart path.

## Fix (TypeScript, not compiled into the native `repo` binary; the unit-cache wrapper runs from source)

- `💾️store/🟦️.ts`: `placedV1` (new) and `restoreUnitV1`: an output whose size and digest equal the cached object (a template whose rendered text is equal) is kept; its mode is fixed, `utimes` refreshes the time in place and the stamp is rewritten. Others go through temporary and rename as before.
- `🧭️remap/🟦️.ts`: `linkCargoNameV1` skips naming when the Cargo name is already the same file (`sameFileV1`) or, for the dependency file, already holds the same text (`sameTextV1`, time refreshed), and always removes its own temporary in a `finally`.

## Tests

- `🧭️remap/🧪️tests/🔗️link-names/🟦️.ts`: new test, naming twice keeps every inode and leaves no temporary.
- `💾️store/🧪️tests/♻️restore-idempotent/` (`🔣️.json`, `🐍️.py` oracle with hashlib, `🟦️.ts`): same-bytes restore keeps the inode and the hard link, other bytes are replaced.

Results: see the last section of this file.

## Test results (all run with `repo test-file`, typecheck with `repo typecheck`)

- `♻️restore-idempotent` 2 pass, `🔗️link-names` 3 pass (new inode law included), `📣️announce` 4 pass, `📦️contract` 26 pass, `🔁️churn` 10 pass; typecheck of the four touched files passed.
- Not reproduced end to end: the claimed digest of the failing dylib is unrecoverable, so a remaining real byte difference between two builds restoring different variants into one lane would still be refused (correctly) by the transfer check and handled by the restart path.
- The next Sourcing launch plus a concurrent `repo cargo --store=shared ... check` is the live verification; the leaked `.cargo-name.tmp` files in the lane are inert and are removed with the lane.
