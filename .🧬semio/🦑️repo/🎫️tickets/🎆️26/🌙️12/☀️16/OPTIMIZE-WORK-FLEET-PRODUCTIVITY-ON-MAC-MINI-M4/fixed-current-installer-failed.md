# "Fixed current dependency installer failed (reference 5317b43e)"

## Thrown where
- `💾️storage/🔒️enforcement/📦️budget/📥️opening/📤️publication/🟦️.ts` (tools-stage funding producer, `fleetInstallScopeV1` install callback) via `repositoryDependencyInstallerFailureV1` (`🩺️installer/🟦️.ts`), which only reported ENOSPC. The dependencies stage uses a different path (`failJavascriptDependencyInstallerV1`, reference 8ef44f48) that already logs the redacted stderr tail; the tools stage kept only two hashes.
- Reference 5317b43e is on m02, m07, m11, m13, m14, m15 (tools stage); the dependencies stage shows the same failure on m02, m07, m10, m11, m12, m13, m14, m15, m17, m20.

## Actual cause (m13, scope `.`)
- m13 `ready-log-dependencies-failed.txt` (15:22): `error: failed to parse patchfile: [token]` / `error: failed to apply patchfile (patches/1.patch)`. `patches/1.patch` is the staged `nx@23.2.0.patch` (patches are numbered by sorted name: 0 = next, 1 = nx).
- The stderr is exactly 182 bytes with sha256 f70b646e..., and that equals the sha of `...parse patchfile: hunk_header_integrity_check_failed...` (reproduced; the `[token]` is that redacted error name). The other tools-stage hash 33590f20 (m07/m11/m14/m15) is a different stderr of the same stage and is not decodable from the hashes alone.
- Reproduced with the pinned Bun 1.4.2 against a local mock registry: of the five historical contents of `🩹️patches/nx@23.2.0.patch` in the store (12b43fcb, c78fe448, aa33297c, 7c14dc0f, head 3a6c5374) only **c78fe448** (m14, 12-18 04:24:34, 155643 B) fails with exactly that stderr; its hunk at line 2047 announces 7 old/new lines and holds 6 (`git apply --numstat`: "corrupt patch at line 2055"). m14 repaired it 6 s later (aa33297c) and the head 3a6c5374 is valid (installs and applies on this server; the server's generations hold 3a6c5374).
- So the workers staged a half-edited transient patch version. Peer trees are not readable from here (no shell), so which replica hash each holds could not be read directly; the byte-exact stderr hash match is the evidence. Same replica-staleness class as `lock-out-of-date-false.md` / `blind-stale-puts-m04.md` (a worker's tree not at the fleet head for a few files). Healing is the replica's rebaseline/resync of that path; the code cannot fix peers' bytes.

## Fixes (code)
1. Early typed refusal naming the real cause: `🚀️bootstrap/📦️dependencies/🩹️patch-integrity/🟦️.ts` (`javascriptDependencyPatchFlawV1`, header-count check agreeing with git apply) is called when the staged patches are captured (`💾️storage/🟦️.ts` `projectPatches`), before any installer starts, for every stage and the funding producer. It refuses with `bootstrap.dependency-patch-invalid` (EN+DE in `📖️texts/🔣️.json`): source patch path, sha256 of the bytes the worker holds, header line, expected and found counts, and the repair (restore from fleet head, sync again). The sha lets the fleet compare a worker's file against the head 3a6c5374 immediately.
2. The installer failure now carries its real cause: `🩺️installer/🟦️.ts` + schema `PatchfileObservation`: message `Fixed current dependency installer failed: patchfile rejected by installer (hunk_header_integrity_check_failed, patches/1.patch)`, cause fields `reason` (`installer-reported-patchfile-invalid`), `detail`, `patch`; every other failure names `exit N` / `signal S` instead of a bare reference (still allowlisted: no raw stderr leaves the module).

## Tests
- `🚀️bootstrap/📦️dependencies/🩹️patch-integrity/🧪️tests/🟦️.ts` (+ language-agnostic vectors `🔣️.json`): oracle `git apply --numstat` agrees on every vector, flaw location asserted, committed patches intact. 3 pass.
- `💾️storage/.../🩺️installer/🧪️tests/🟦️.ts`: extended with the real m13 stderr (sha f70b646e... asserted) and exit/signal naming. 3 pass.
- Neighbours: member-providers 5 pass. The texts catalogue test has one failure unrelated to this change (`reset.current-intent-changed` unused, another agent's key); my key is used and present.

## Not done
- No peer-side repair (no shell on peers). Next step on the fleet: after this code reaches workers, the refusal prints the worker's patch sha; workers that differ from 3a6c5374 need their replica rebaselined for `🩹️patches/nx@23.2.0.patch`.
