# Lane RGI: relieveGraphImage option typing (12/11)

## Done
- Intent: the feature is implemented. The host service (`resident/🏛️service/🌐️host/🟨️.mjs` ~l.339) relieves the graph cache image on a disk-full attach error once per request (`options.relieveGraphImage ?? relieveFullGraphImageV1`, logs `graph-image-relief`, retries when relieved). Only the hand-written declaration lacked the option.
- Fix: `HostServiceOptionsV1` in `resident/🏛️service/🌐️host/🟨️.d.mts` now declares `relieveGraphImage?:(workspace,{signal?})=>Promise<GraphReliefV1>` (type imported from `🧹️cache-gc/🚀️launch/🟦️.ts`). No schema: this is an in-process injection seam, not a wire/schema type.

## Verified by
- `repo typecheck --local` on sidecar + resident (498 files): no `relieveGraphImage` error; no error in `🌐️remote-execution/🛰️sidecar`.
- `repo test-file` resident `🧪️tests/🌐️host/🟦️.ts`: 43 pass, 0 fail.

## Not done (outside sidecar; peer work in progress, left alone)
Resident typecheck still has 18 errors in tests/decls: `sliceUnmeasuredBookingV1` (missing in slice-pool limit .d.mts; 2 tests), `consent/🚧️blocked` undeclared exports (consentGrantFreshV1, consentIdentityStateV1, rememberConsentGrantV1, resolveResponsibleBinaryV1, responsibleBinaryV1), `liveServicesV1` undeclared + `"fallback"` kind in older-service-fallback test, `🛡️consent-service` tests passing `{directory,tag}` vs `{exits}`, `🚪️client/workspace-root.test.ts` (root option, maximumFrameBytes), `🔒️shrink-keep` l.33, `🚧️consent-blocked` l.29, `🧭️invocation/🛰️plan/🟦️.ts` l.172 `equivalent`.

INSTALL REQUEST: none needed for correctness (declaration only; runtime unchanged).
