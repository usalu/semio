# Snapshot Output Candidate

Unapplied point-in-time proposal: the snapshot planner reuses the existing build-mode resolver only when the exact mode placeholder appears, then applies its existing path confinement check. Source SHA: af33fa71cad0cfe2bc8c03252adc90edfed569069088ef33e1bacfe4b4699cd9. A peer comparison, dependency-cycle analysis, schema review, full typecheck and sealed build remain required.

The original live planner failed the selected release and prototype fixtures with `source.pattern`. After correcting a syntax typo in additional ticket tests, the refreshed in-memory candidate passed 12 tests / 22 expectations, including both configurations, default and fixed modes, conflicting flags and environment, unrelated placeholders and traversal-like values. Ajv validated the mode and SQLite independently constructed the expected path. This is a direct unsealed test of a proposal; source was not edited, and full typechecking, the existing broader suite, shared-head comparison and publication safety remain unverified. A follow-up server read timed out.

At 04:23 a further direct unsealed test resolved the real `repo-mcp:build` release target to its five declared release artifacts, with no prototype artifacts; the expanded candidate suite passed 13 tests / 23 expectations. This is still an in-memory proposal, with no shared-head comparison, full typecheck or published build verdict.

At 04:24 the expanded in-memory suite passed 15 tests / 25 expectations, adding inherited build mode and literal output checks. The proposal remains unapplied and lacks a full typecheck or fresh server comparison.

At 04:26 the candidate passed 17 direct unsealed tests / 27 expectations after adding both separate configuration-flag forms. The server comparison and full typecheck still remain unavailable; the candidate is not applied.

At 04:27 the candidate also passed the existing source-plan regression: 1 test / 16 expectations against its Python oracle, with 27 unrelated tests filtered out. This remains an in-memory unsealed run, and the broader suite and typecheck were not run.

At 04:30 a further read-only planner-head query was canceled while waiting, to avoid competing with the build; no fresh server comparison was obtained.

## 04:55 UTC guarded source change

A fresh g1-server read matched local source SHA `af33fa71cad0cfe2bc8c03252adc90edfed569069088ef33e1bacfe4b4699cd9`. The same daemon PID remained unsealed and the recent attestation reported synchronization off. After preserving and mirroring both original and candidate bytes, the tested three-hunk planner change was applied locally with SHA `5c2efdb34ccc7579f854d38ccee543af7418f2b67bb877c45d2fa597a98ad5c0`. The actual edited source passed 17 direct unsealed tests / 27 expectations and the existing source-plan regression / 16 expectations. A supported focused typecheck was submitted; no sealed build, publication, snapshot retry or full typecheck has yet passed. Remote source can move after the point-in-time comparison.

At 05:01 a bounded literal-import audit of the snapshot planner visited 12 local modules before the change and 332 afterward; neither graph reached a hub path. This indicates a substantial dependency expansion and does not prove or disprove the cause of the separate hub scope refusal, because computed imports and non-import resource reads were excluded. A smaller shared build-mode resolver extraction is being investigated; the current applied planner is not a final performance validation. See `snapshot-import-audit.md`.
