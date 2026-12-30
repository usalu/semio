# Safe repeat staging retention

## Evidence

The existing A/B/C fixture establishes that the local receipt's latest release is not evidence of the release accepted by Pages. The publisher currently retains the receipt's immediately previous release and the optional independently confirmed deployed release. With no confirmation, the third publication deletes A. The additional language-neutral fixture consumer `dwg-repeat-retention.test.ts` checks each staged generation's bytes and receipt digest against Noble SHA-256. Run `20261227T112459357Z-17025-hbyxo7` fails at C with ENOENT for A after six earlier assertions; this is the expected red regression on the current publisher. This test runs against synthetic checkouts only and makes no live deployment claim.

## Retention invariant

For a versioned site, carry every previously receipt-owned `r/<release>/...` file forward into the next receipt and installation, preserving and validating its recorded bytes and digest using the existing retained-file path. Include the incoming release and preserve existing immutable collision checks. This makes repeated staging independent of the current deployment status; failed or interrupted staging must leave the preceding receipt and files recoverable. The change belongs in the shared publisher's retention selection, with a matching test update: the old unpinned test's expectation that A disappears becomes an expectation that all generations persist. Preserve stable roots under their existing rules. Do not recover or claim files already absent from the receipt, and fail closed on damaged retained bytes.

This policy intentionally does not garbage collect generations. It avoids silent removal even if a pending deployment, rollback, or browser still references an older bundle. Storage grows; report retained release count and bytes so any future bounded reclamation is explicit. Never infer live identity from the newest staged receipt, a local Git HEAD, a successful push, or a pending deployment.

## Future reclamation

A separate explicit cleanup operation may be designed only once authoritative evidence can bind the Pages production deployment's successful, accepted commit identity to a verified receipt and release assets. Its snapshot must cover concurrent and pending deployments, rollback policy, and client asset lifetime, and must be revalidated at deletion under appropriate exclusion; uncertainty, a missing release, stale evidence, API errors, or an unrecognized checkout must retain everything. An accepted deployment alone is insufficient proof that older clients or rollbacks no longer need assets. No provider API identity was verified in this investigation, so there is no evidence-based deletion here.

## Scope and next action

No shared publisher source, active staging script, live checkout, deployment, or Git state was changed. After the active release is safe to modify, implement the invariant and run both A/B/C tests, expanding coverage to failed installation and collisions. The existing receipt schema can represent multiple generations through its file list; confirm validation, path handling, resource limits, cancellation, and rollback under the shared publisher tests before rollout. This design cannot restore A if a prior staging already removed it; restore from independently verified owned release bytes before claiming retention.

## Isolated candidate and exact patch

The proposed publisher change is one selection expression in `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts`:

```diff
-      const previousRelease = [previous?.release, deployedRelease].some(id => id !== undefined && file.path.startsWith(`r/${id}/`));
+      const previousRelease = /^r\/[a-f0-9]{12}\//u.test(file.path);
```

The existing `release` gate restricts this selection to versioned publications, while the path pattern selects only generation paths. The current schema validates the receipt and each owned file's size and digest; retained paths are checked before installation, and a missing retained path fails. The existing accumulated size budget includes retained files and incoming files without double-counting colliding paths, and its limit is exclusive. No schema change is necessary. A previous deployedRelease is still validated and carried forward. The policy does not repair generations already absent from ownership.

`dwg-repeat-retention-candidate.test.ts` uses a Bun loader hook to replace this exact single expression in memory, checks that its source occurs exactly once, and never modifies or copies the publisher. Run `20261227T112950222Z-30591-ftn068` passed 2 tests and 27 assertions: A/B/C retention with independent Noble digests, and budget-at-boundary, missing and modified A scenarios verifying receipt and index remain unchanged, no C file is installed and no apply progress occurs. It runs only in an isolated synthetic checkout. The direct regression remains red on the unchanged publisher. Prior tests `dwg-repeat-release.test.ts` and `dwg-preview-publication.test.ts` passed unchanged against the current publisher (run `20261227T112935666Z-29853-6sc7s5`, 15 assertions); they were not run against the injected candidate. After applying the patch, change the former's unpinned A expectation from false to true, then rerun both existing tests and the direct regression. Add the candidate failure scenarios to a real publisher test and rerun them without injection.

The fail-closed result means no new publication is installed in the checkout. The publisher may write a sibling staging workspace before a later budget or digest failure; it also recovers a pre-existing interrupted journal before checking the new publication. Therefore the candidate does **not** establish a guarantee of zero filesystem writes or zero recovery writes. A strict requirement that all checks precede even temporary staging writes requires a separate preflight and race/custody design. The current tests establish the no-new-installation guarantee for clean synthetic checkouts only.

No shared publisher changes were applied during the active finite build. The staging script imports the publisher at runtime after the build, so changing it before staging can affect the in-flight release; whether the source-cut digest includes this publisher was not established.

## Installed policy

The shared publisher now retains all receipt-owned versioned assets when it has no confirmed deployment identity. With an explicit or already recorded deployment identity, the existing retention of the previous and deployed generations still applies. The shared suite exposed a different intermediate policy that would have retained unrelated releases even with a known deployment, so the final change is scoped to the unknown case.

The full static-site suite and four DWG staging tests passed against the actual publisher in `20261227T120617337Z-66490-1dbuqa`, with 26 tests and 268 assertions. This includes independent receipt digests, unknown and explicit deployment histories, budget and damaged-retained-file rejection, rollback, and preview custody. The candidate loader was removed. Its failure cases now run directly in `dwg-repeat-retention-failures.test.ts`; the A/B/C success case remains in `dwg-repeat-retention.test.ts`. Tests used synthetic folders. No live Pages files were installed by these tests.
