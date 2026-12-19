# Promotion stays live while the tree is torn

## Failure modes
(a) One import of a file a peer has not replicated yet (`ENOENT <import>` in capture) failed the whole capture on every machine; the existing last-proven fallback only covered syntax/validation refusals after a successful capture, never a capture that could not finish.
(b) A dangling `node_modules` link (`Cannot find package '@semio-tech/framework-filesystem'`) failed package resolution during capture, so the snapshot holding the fix could not be promoted.

## Design
Pure decision in `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🩹️torn-import/` (`🔣️.json` rounds 32, reasons, `currentSettleMilliseconds` 30000; `🟦️.ts`): `tornMissV1(state, {path, importer}, provenHas)` answers
- `proven`: the missing file is in the last proven snapshot, read from those bytes (hole `proven-bytes-for-absent-file`, file fingerprinted as absent so the seal stays fresh until it appears, then drifts and re-promotes);
- `restart`: no proven bytes for it, so the importer falls back to its proven bytes (`importer-held-at-proven-bytes`, live bytes reported as `held`, like a syntax hold), or, if it is new or already held, leaves the closure (`importer-left-the-closure`) and its own importer is judged the same way (cascade);
- `refuse`: the entry itself, or nothing left to try. Without a proven snapshot nothing changes: the tear still refuses.
Coherence: every outcome imports only files of one group (live file with live imports, proven file with proven imports); the later export/schema checks and `lastProvenFallbackV1` still run on the result. Only a module outside the walked closure is ignored for free (the closure is per entry); modules inside it are held or removed, never mixed blindly.
- Walk (`🔏️authorizers/🟦️.ts`): `capture()` consults `tornMissV1` on ENOENT/ENOTDIR when `proven` is given; `traverse` restarts the walk (max 32 rounds, memo bypassed while a state is active, memo not written when holes exist); new `nxAuthorizerCapturedHolesV1`.
- Dangling link: a package specifier whose resolution fails in a promotion capture is answered by the workspace manifests (`workspaceSource(specifier, force)`), independent of `node_modules` (`workspace-source-for-dangling-link`).
- Promotion (`🏛️sealed/📤️promotion/🟦️.ts`, `🔁️promoter`): candidate carries `holes`; tree fingerprint takes `absentHoles` (`sealedTreeOfCaptureV1`); notice `holes` lists exact paths and importers (EN/DE, new texts `settling`, `holes` in `🏛️sealed/🔣️.json` + schema).
- Current seal (`repo-mcp:install`, `current`/demanding): the existing ENOENT retry (captureRounds x settleMilliseconds, about 18 s) is extended by `currentSettleMilliseconds` (30 s, about 20 more rounds of 1.5 s); a `settling` notice names the missing path and its importer; the final refusal row already reads `<importer>:0:0 ENOENT <path> ...`.

## Files
New: `🔏️authorizers/🩹️torn-import/🔣️.json`, `🟦️.ts`, `🧪️tests/vectors.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🧱️capture/🟦️.ts`.
Changed: `🔏️authorizers/🟦️.ts`, `🏛️sealed/🟦️.ts`, `🏛️sealed/🔣️.json`, `🏛️sealed/🧬️schema/🔣️.json`, `🏛️sealed/📤️promotion/🟦️.ts`, `🏛️sealed/🔁️promoter/🟦️.ts`.

## Tests (bun, targeted)
- torn-import vectors + brute-force oracle (400 random graphs: every answered closure is import-coherent and exists for the brute force) + loop guard: 9/9.
- real-capture tests (temp trees): missing target read proven, importer held, new importer leaves closure, refusal without proven, intact tree no hole, dangling workspace link answered: 5/5.
- sealed store tests 35 pass (incl. policy schema/bilingual placeholder check with the new texts).
- Failing, not caused here: `🧪️tests/🛟️last-proven/🟦️.ts` vector tests (a peer's test passes a `capturedHeld` option the function does not take yet), `installed package targets do not require captured images`, `📦️workspace/🧪️tests/🔌️installed.test.ts` (wrong import path), `📦️workspace-cut` (needs SEMIO_TEST_ARTIFACT_DIR; passes with it).

## Not done
No end-to-end `repo-mcp:install` run; holes are reported as notices only, not persisted in the receipt (needs receipt schema change). The settle wait is a fixed 30 s, not adaptive to replication lag.
