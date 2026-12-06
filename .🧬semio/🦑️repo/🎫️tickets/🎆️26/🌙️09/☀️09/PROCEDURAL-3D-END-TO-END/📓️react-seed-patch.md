# React Seed Identity Patch For Review

These are insertion snippets for the current owners, not an applied patch. They preserve the ordinary hot-update call: the new digest assertion is supplied only by the startup seed. React's private seed still needs coordinated support/extension and live-source custody for a complete session guarantee; see the limitations below.

In `🧑‍💻dev/♻️activation/🪪️instance/🟦️.ts`, import `artifactFiles`, `PREVIEW2_VENDOR_RELATIVE`, `MODULE_SHARD_DIRECTORY`, `FONT_ASSET`, and `activationFilesDigest` from the same real owners used by activation execution. Add `fontAsset: string` to the input of `seedServeInstanceV1`. After copying its shared directories, and while its caller holds the font reader, derive the support digest from the exact private copies:

```ts
const support = new Map<string, string>();
for (const directory of [PREVIEW2_VENDOR_RELATIVE, MODULE_SHARD_DIRECTORY]) {
  for (const [name, path] of artifactFiles(join(layout.modules, directory))) {
    support.set(join(directory, name), path);
  }
}
support.set(FONT_ASSET, input.fontAsset);
const supportDigest = await activationFilesDigest(support, input.signal);
```

Add an optional `verifySourceDigest?: (digest: string) => void` to `stageServeInstanceComponentV1`'s existing input and call it immediately after its existing first `activationComponentDigestV1(source, signal)`. The later existing private-stage digest comparison remains mandatory. In the seed loop pass:

```ts
verifySourceDigest: digest => {
  const composite = createHash("sha256").update(supportDigest + digest).digest("hex");
  if (composite !== row.artifactSha256) throw Error(`Activation artifact differs: ${row.pluginId}`);
},
```

Pass the existing `sourceContentSha256` only after this check. On mismatch no new component copy or private receipt is published; the source digest is not relabeled. On a replacement during copying, the existing independent stage digest check refuses B when the initially checked body was A. If the private copy is already complete and still hashes as A, it can legitimately publish captured A even if the source name now resolves to B: the test verifies the exact staged bytes, not a fictional source lock.

In `🧑‍💻dev/♻️activation/🌐️serve/🟦️.ts`, invoke the seed within `withInfiniteFontArtifactV1`, with an invocation-issued control, and pass `join(artifact.path, FONT_ASSET)` as `fontAsset`. Use the same mode and support digest framing as `🏃️execution/🟦️.ts`; recheck the owned font artifact before returning from its callback. Held-cut runs require their prepared font reader, not the live publication. The eventual Vite font input capture must be bound to the same font identity, or a separate font replacement can still occur after the seed callback. The callback must preserve cancellation and not use a raw unowned path.

The current seed swaps `layout.extensions` before the checks. The patch must not claim extension correctness: extension install rewrites JS, and its packageHash metadata is a claim, not a byte verification. The correct follow-up is to stage the private extension tree separately, validate its publication under its real owner and bind it to each exact component/support identity, then atomically commit it with the activation receipt; a failed check must leave an already-running instance unchanged. Likewise, copy the private support tree to a temporary root before checks when a warm running instance may exist, then publish only after validation. Group input read custody or verify owned browser receipt and the selected producer identity throughout this decision; the source-copy digest alone prevents this specific A/B relabel but is not a substitute for publication authority or an immutable WGPU session.

Fixture `activation-seed.test.ts` currently uses a deliberately minimal old API. To exercise the changed seed, supply a genuine fixture font path and a support digest derived from its byte inventory; construct the shared composite receipt using that support digest. Expected outcomes: matching A succeeds; publication B with receipt A is rejected before changing the private row/body; already-copied A followed by source-name replacement B is allowed when the staged A bytes remain exact and its retained authority is still valid. Add a distinct forced replacement before/during copy that makes stage digest differ, and cancellation before commit. Test with actual repository artifact readers for custody, plus the ticket's fixed Python SHA-256 vectors, AJV schema and SQLite equality oracle. No compiler is needed.

## Implemented Narrow Binding

Startup and journey reseed now share the owned font reader and require composite receipt matching. All module digests and support/font are checked before any mutable instance publication; those module digests are reused during staging. The bounded ticket regression and existing staging fixtures pass. This uses a point-in-time preflight of shared support and module paths, not held grouped browser custody: a concurrent replacement after preflight can still produce a partial update or an unverified support swap. Extension byte identity and the later Vite font capture are not yet bound to the same retained generation. Synthetic tests do not establish live font or received-cut custody integration.
