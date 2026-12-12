# Original wall contact stage

Product-only `🗑️generated/qh` is based on `qg`. Patch SHA-256: `75a9ca57f8a6b1b9627106f476b6fedff0223289bf8b660a959eb794dd3d4c59`. It adds the two parent-row checks before admitting a contact source: the target band and target neighbourhood row must still be published. A published omitted band or false membership remains a present row.

The real-issued House neighbourhood test now advances contacts, compares its south/east endpoint node with the warm `joins::join` result, checks the coincident other-storey endpoint is excluded, and exercises contact cancellation and funded closure. Separate cases begin band or neighbourhood retirement, then require a new contact owner to refuse without retained progress and remain terminal. The stale-parent cases do not assert the exact new error kind or message; another source error could satisfy that particular assertion.

The first-party in-memory patch parser verified all 28 exact preimages and postimages plus both input pins in `20261211T022315172Z-77068-ibcx1d`; `readPatchStageV1` accepted and verified the 28 entries and two inputs in `20261211T022337843Z-77371-2s2tzy`. Independent read-only `git apply --check` passed `20261211T022337852Z-77370-r73so1`. Installed nightly rustfmt parsed the wall owner, joins, and test postimages in `20261211T022348302Z-77556-vpsdus`. The generator and verifier are `ifc-wall-contact-fixture-stage.ts` and `ifc-wall-contact-fixture-syntax.ts`.

No Rust compiler, mounted job, overlay, or GUI ran under the current capacity hold. The issued-read source binding, warm comparison, cancellation, stale-parent refusal and paid close are authored but not typechecked or executed. qh is frozen.
