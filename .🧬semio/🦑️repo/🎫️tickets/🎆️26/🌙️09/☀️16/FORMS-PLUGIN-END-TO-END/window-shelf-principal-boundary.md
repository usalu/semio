# Window shelf principal boundary

The shared keptWindowConfigsV1 singleton serves independent shell roots, so it cannot safely hold one global principal. Every shelf operation needs a per-shell authority supplier and an exact principal snapshot. Capture must recheck both principal and document after each asynchronous read and bind the chosen namespace before put; an A capture may only write A’s namespace, even if authority changes before the transaction settles. The in-memory held cache, pending capture/coalescing key, index and eviction must also be qualified, and forget must affect only the current principal.

## Production call sites

- DocumentLibrary/🪝️shell/🟦️.tsx:123, 629, 822 restores; startup at 629 runs from plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts:140 before ShellDocumentHost is bound. It needs an explicit per-shell authority callback passed into startup, while later library actions need it on ShellDocumentHostV1.
- ShellHost/shell-actions/input-funnel/🟦️.ts:496 and host-effects/dispatch-media-and-extension-effects/🟦️.ts:54 capture direct and continuation writes.
- ShellHost/backbone-worker/document-event-messages/🟦️.ts:324 restores an incoming archive; document-transfer-tabs/scope/🟦️.tsx:795 restores an attached program.
- ShellHost/document-transfer-tabs/document-transfer-ref/🟦️.tsx:523 names a deferred capture; shell-uri-documents/close-document/🟦️.ts:142 forgets a document. Both require the same principal envelope.

## Native restore race

KeptConfigProgramV1.loadWindowConfigPack(instanceId, entry) is a Promise<void> with no cancellation signal, account/incarnation argument, or authority check. Checking the principal immediately before the call does not prevent an already-started load from applying after an account switch. Account changes initiate asynchronous session retirement in spawned-session/update-space-panel; first sign-in instead refreshes the same program, so it is not an immediate general guard. A safe implementation needs an operation lease validated at the native application boundary, or a provable host lifecycle barrier that retires/quiesces the program before publishing the new authority. Merely checking after the load returns is too late. Unverified startup must also defer a guarded restore until authority becomes confirmed; skipping restore permanently would lose same-owner continuity.

The current InputView handover principal selector gives local-only an explicit browser-profile scope and returns null for unverified hub states. It is not yet a per-shell persistence authority service for the non-React callers above. No shared shelf production files were changed in this trace: adding a key prefix to only the React entry points would leave startup and continuation paths inconsistent and could expose an in-flight old-principal pack. The previously noted two-reload acknowledgment and transaction receipt gaps remain independent.

## Scope contract preparation

window-shelf-scope.json and window-shelf-scope.ts contain language-neutral account, hub, document, local-profile and unresolved-authority cases. A small reference map and independent Ajv schema passed run 20261229T140639557Z-48679-ag4n5e. This is a specification model, not verification of the actual shelf or of account-switch races.

The native owner confirmed that its loader checks cancellation between turns, but the web loadWindowConfigPack API exposes neither a cancellation handle nor its operation identity. A native authority command queued behind the running load cannot revoke it in time. A host barrier would have to gate actual account/session exposure and drain old loads before the new account is shown; the draft-principal React context by itself does not gate the rendered canvas. Native coordination remains open.

## Stable local-only policy implemented

Automatic window shelf capture, restore, naming and forget now run only for local-only shells. The hub environment is read once in the mounted shell via useMemo with an empty dependency list; local-only means that immutable hub environment is absent. A hub-configured shell, including signed-in, signed-out, pending and unavailable, does not use this automatic shelf. Startup receives its permission explicitly before the DocumentLibrary host is bound. Other library operations receive a per-shell host callback; no global principal setter was added.

The shelf and its index now use a local-profile namespace. Unqualified older packs cannot be read because they have no evidence identifying the principal that wrote them. This means older local-only window settings are not automatically migrated. Existing local-profile receipt callbacks still receive the actual runtime document key and acknowledge the exact input generations after shelf commit. This policy does not provide persisted window settings for authenticated hub shells, nor does it partition the separate pending-input journal.

Window shelf tests passed 25 of 25, including local receipt cases, policy matrix, failure retry and refusal to read an unqualified pack (20261229T141048289Z-60529-4uxnf6). Real DocumentLibrary startup tests passed both denied and local-allowed restore paths (20261229T141210328Z-63977-hymz9t). Nine edited source files syntax-transpiled; full typecheck and browser rebuild remain outstanding. Native coordination confirms that an in-flight load requires exact instance retirement for revocation, and first hub sign-in lacks that barrier; thus authenticated shelf restoration remains disabled.

## Combined local restart model

The separate shelf-reload.test.ts and shelf-reload.json exercise the actual pending-input and window-shelf owners with an in-memory transactional shelf and jsdom localStorage. Two newly constructed pending owners both recover Momo while the exact generation’s shelf transaction is held; its committed receipt then removes the handover, and a fresh shelf owner restores Momo from the local-profile namespace even with an unqualified pack present. Ajv independently validates the two-reload observations. The combined shelf suite passed 26 of 26, run 20261229T141418762Z-69497-uheaq6, and the renderer suite list now includes this test.

This deterministic owner-level call model does not exercise browser process reload, the native generation propagation path, or deployed site bytes. Browser validation remains required when a fresh build is available.
