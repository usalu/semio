# Opt-in CAD archive member replay witness

The public release smoke remains the acceptance gate. The separate [archive witness](cad-archive-member-witness.mjs) adds a private diagnostic for the reload failure reproduced on `305d2887ceb9`. Its default mode scans one exact packaged renderer JavaScript asset without launching Chrome. It locates four scoped points in the archive transfer class and compiles the corresponding CDP conditions. The optional browser mode uses a new Chrome context, an ephemeral read-only loopback host, and a synthetic two-Line document. The debugger conditions return false so they do not deliberately pause the page. The served renderer and guest files are the original packed bytes.

The four observations are:

- `merge-input` records the archive passed to the actual merge command.
- `live-archive-read` records replies to existing `ReadDocumentArchive` commands. It observes application reads already issued during persistence and recovery.
- `direct-refusal` records the command sequence, operation and fault code when the matching reply is an `Error` frame.
- `acknowledged-terminal-fault` records the merge operation and fault code after the archive state machine acknowledges its terminal status.

Archive records include ordered member ordinals, reference and parent identity tuples, owner slot, child ID, envelope sizes and SHA-256 digests, and root Pack/SPR sizes. Each observation caps member count at 32 and copied envelope bytes at 2 MiB. The browser JSON holds at most 48 observations and 16 fault messages. No raw archive body is printed. Time stamps reflect when archive data was captured, before digest completion. Breakpoint resolution count and observer errors accompany the capture.

The public app console and existing hop traces show the lifecycle failure. They do not expose the archive frame class or both member lists. The sampled live archive-read response can be before or after the operation under investigation and may carry another actor's view across reload. Browser storage contains the saved side in IndexedDB `semio-browser-documents`, with the exact synthetic document ID in `heads` and bytes under that head's key in `archives`. In an active saved document the current-row Download action invokes the live archive exporter. A different saved row downloads stored bytes. Reading those public surfaces can provide an additional pair of snapshots, but the actual live comparison happens inside Rust and its exact same-turn roster is not exposed by the browser. The opt-in witness does not issue extra archive read commands or infer same-turn roster equality from its samples. Only add a Rust-side bounded inventory if the mismatch repeats after the receiver repair and the sampled metadata cannot explain it.

## Verified renderer plan

The four unique points were located in `/r/305d2887ceb9/assets/BAEdxLRL.js`, SHA-256 `cf5a056f4877050a5a8f8fd6bc091dd9c27fe4a2553076461c848fe17e507937`. Static checks ran without Chrome. Mock CDP registration and expression evaluation distinguished both fault paths and validated bounded member metadata against a known SHA-256 vector in run `20261226T184204685Z-96600-xiqhou`. Runtime breakpoint relocation and the synthetic Chrome sequence are unverified. A source change that changes the minified driver shape causes the default preflight to refuse ambiguous anchors.

```sh
repo tools exec --light node -- "<ticket>/cad-archive-member-witness.mjs"   /Users/ueli/.sbc/r4dec26-routes-qual 305d2887ceb9 BAEdxLRL.js
```

When the exact repaired guest has had an uninstrumented release smoke and the archive mismatch still needs diagnosis, run the opt-in counterpart using that private stage, its release ID and the JS basename containing `no answer to seq`. Use a single guarded Chrome reservation.

```sh
SEMIO_LANGUAGE=en repo capacity run --memory=2000 --cpu=2 --   repo tools exec --light bun -- "<ticket>/cad-archive-member-witness.mjs"   "<stage>" "<release>" "<renderer.js>" --browser
```

A missing event with unresolved points is an instrumentation gap. A direct refusal confirms that the AppChannel path can reject before its normal unmergeable handling. An acknowledged terminal refusal with the same code should enter that handling. If both are present, correlate by operation sequence and phase before drawing a conclusion. The browser diagnostic can perturb timing and does not qualify a release.

## Browser recovery checks actual archived member identities

The folder read-back's post-load verifier previously considered only top-level string fields. A decoded archive member consists of an ordinal, nested reference and owner, and envelope bytes, so all actual entries projected to the same empty key. A single unrelated member could let an incomplete archive appear ready. The verifier now uses the actual wire type and compares the full reference plus owner parent, slot and child ID. Reordering, renumbering, re-encoding and derived extra members remain valid. The local browser path receives canonical snake-case wire directly and exposes no ownership alias map. Rust may prune superseded member entries from an inconsistent historical archive while discovering the current head. The browser has no receipt describing those removals. The product test uses current archive-shaped members.

Run `20261226T204757335Z-7405-z6ye8x` failed eight identity checks against the old verifier. Run `20261226T204829496Z-8420-c0dp3r` passed all twelve cases after a real binary archive encode/decode and independently reproduced every verdict with SQLite. Full Vitest and Chrome were deferred while the managed guest used host capacity. Production source SHA-256 `c9fab537141f4ab0bccf9b092ca576f0168e298636828599a66f3551b98a56f1`, test SHA-256 `328f12092de9fc423d4d8d3af74d1916986cb95016d0cbc2c1293909e1011fd2`, neutral fixture SHA-256 `1ba68bf01c9a78860c36a8047361f19497b466a77e97c4f34a7ee6a6beb4092f`.

For an independent Window Pack assertion, apply Top View to Shape after the saved-row reopen, wait for the corresponding kept config to reach the `semio-window-configs` shelf, then require the exact guest-published `data-camera-json` after a plain reload. The same check should still compare scene IDs. The New action clears locally kept settings through the folder-forget callback, so the camera change belongs after New when running the combined witness. A correct scene with a lost camera isolates a Window Config restore failure from a successfully restored document.
