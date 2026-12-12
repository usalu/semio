# Lane RSD: resident typecheck 18 errors (12/11)

## Done
- Declarations completed to the real exports: `slice-pool/🧱️limit/🟨️.d.mts` (`sliceUnmeasuredBookingV1`), `🔐️consent/🚧️blocked/🟨️.d.mts` (`consentGrantFreshV1`, `consentIdentityStateV1`, `rememberConsentGrantV1`, `resolveResponsibleBinaryV1`, `responsibleBinaryV1`), `🚪️client/🛰️plan/🟨️.d.mts` (`liveServicesV1`; `connectHostV1` options `fallback/equivalent/probe/live/root` and result `fallback/equivalent`; `requestPlanV1` `equivalent/probe`, which fixes `🧭️invocation/🛰️plan/🟦️.ts:172`; `waitMessagesV1` keys `equivalent|fallback`).
- Runtime (client `🛰️plan/🟨️.mjs`): `workspace-root.test.ts` was right, the API lacked `root`. `connectHostV1`, `requestHostStatusV1`, `holdHostV1`, `retireHostServiceV1`, `withRestartOwnerV1`, `lastAccessDenialV1` now take an optional `root` passed to `hostEndpointsV1(...,root)` (default unchanged: cwd). `requestPlanV1` deliberately does NOT forward `root` (first attempt broke 7 consent-service tests: service tags are cwd-derived; reverted).
- Test fixes: consent-service `spawnService` target typed `{exits,tag}`; workspace-root `maximumFrameBytes`, `onError` returns void, `expected as string`; shrink-keep `keep as number`; consent-blocked expected typed to the step union.
- Removed `tests/📐️unmeasured-booking/🟦️.ts`: a byte-copy of `📐️unmeasured-share` (max semantics, the wired `sliceUnmeasuredShareV1`) importing the wrong name `sliceUnmeasuredBookingV1`, which has min semantics.

## Verified by
- `repo typecheck --local --all-errors` on resident: 30 -> 12 errors; the 12 left are all outside resident (host-capacity 2, native-build growth, mcp green, authorizers 4, fleet-status 2, shared-worktree tiers/replica). 0 resident errors, 0 resident declaration drifts (`typecheck --declarations`).
- `repo test-file`: workspace-root 1/1, older-service-fallback 9/9, consent-service 31/31, shrink-keep 6/6, consent-blocked 5/5, 🌫️unmeasured-booking 4/4.

## Not done / flag
- Design conflict left for the owner: `sliceUnmeasuredBookingV1` (min: guess capped at share, test 🌫️) contradicts the wired `sliceUnmeasuredShareV1` (max) and has no production caller; delete or wire it.
- The other 12 non-resident errors belong to other lanes.

INSTALL REQUEST (RSD): client `🛰️plan/🟨️.mjs` gained an optional `root` (no behaviour change without it); install only with the next generation.
