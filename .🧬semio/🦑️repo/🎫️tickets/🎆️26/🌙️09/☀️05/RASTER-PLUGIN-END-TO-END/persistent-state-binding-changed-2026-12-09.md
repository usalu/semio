# Persistent state "immutable binding changed" (2026-12-09)

## What failed
`repo ./📜️script.ts dev playground raster react prototype` died in the dev-state step with `Persistent state immutable binding changed` (withBound in `🧰️framework/🔨️modules/🏃️process/💾️state/🟦️.ts`, log `raster-dev2.txt` line 23845).

## What the check is (and is not)
The single throw site compares only three identity fields of two records stored beside the products image, `persistent-development.json` (Binding) and `persistent-development.pending.json` (Intent):

- `directory` of Binding and of Intent against `persistentStateLayoutV1(parent.root).directory`,
- `policy` digest of both against the digest of the private Policy,
- `allocation` of Binding against `allocation` of Intent.

Backing `dev`, `ino` and `size` are NOT part of it. They are checked later and separately ("Persistent state backing changed from original binding", with `dev` exempt through the remount proof of the other agent's in-flight work). So image growth, remount or a changed device number cannot raise this error; the growth/remount hypothesis is ruled out for this message.

## Evidence on the live store
- Both records are unchanged since 2026-12-04 05:12 (birth = ctime = mtime), allocation `b439dde6...` in Binding, Intent and the products journal, same directory, same policy digest `dc9d73b6...`, which equals the digest computed from the current Policy.
- The layout computed from the current code equals the recorded directory.
- No second binding file exists under `.cache`; machine boot is 2026-12-04 01:50, the image's boot session is unchanged (no reboot).
- The restarted raster dev server (log `raster-dev3.txt`) got past the same step and serves.
So with all inputs unchanged, the comparison holds now. The run that failed read a different value than what is on disk now (most likely `parent.root`/directory or a record read while the products image was grown or remounted by the concurrent storage work; the products backing `p/fixed.dmg` grew to about 18 GB at 04:24). I could not reproduce it, so I do not claim a proven cause.

## Change (diagnosis and regression, no behaviour loosened)
- `💾️state/📥️recovery/🟦️.ts`: new `persistentStateBindingChangeV1(expected, binding, intent)` returns the first changed identity field with found and expected value, in English and German ("... / ..."), or `undefined`. It documents that dev/ino/size never belong to the immutable binding.
- `💾️state/🟦️.ts`: `withBound` uses it; the refusal now reads `Persistent state immutable binding changed: binding.directory is X but this run expects Y / ...`. A real swap (directory, policy, allocation) is still refused.
- Test `💾️state/🧪️tests/🔬️binding.test.ts` (2 pass): grown/remounted backing facts (dev, ino, size, receipt) are accepted; a swapped directory, policy or allocation is refused with a bilingual reason naming the field. The existing state suite (8 pass) still passes.
- Promoted with `SEMIO_REPO_SEAL=promote repo fleet status` (sealed snapshot a5719f3030d0). No native code changed; no install started (`repo run repo-mcp:install` is already running, pid 20705).

## Next
If the error recurs, its text now names the exact field and values, which decides between a moved root, a policy change and an allocation mismatch. Rerun after the install completes.
