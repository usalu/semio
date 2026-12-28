# Local-site pinned proof owner

The missing `🔌️plugin/📦️model/📸️local-site-proof/🧊️held.ts` is imported by the local-site browser group and local-site session producer for `requirePinnedLocalSiteSelectionV1`, `withFrozenLocalSiteHeldModelsV1`, and the `PinnedLocalSiteSourceV1` type. The ordinary distribution BuildScript does not invoke that guard. The separate `📸️local-site-proof/🟦️.ts` performs live source verification and held snapshot/lock equivalence; it is not an issuer for the missing pinned claim.

A repository-wide source search found no live pinned claim issuer. The missing file was not found in the retained cuts, ticket history, or git path history. The neighboring producer test names an older `withFrozenLocalSiteModelsV1` interface rather than the current held-model call. Further, the producer dereferences `.variant` from `nativeBrowserSiteSelectionV1`, which currently returns boolean. These mismatches leave the pinned native local-site contract insufficient to restore its issuer and verification safely from surviving sources. No proof or fallback was fabricated.

The root worker moved the distribution runtime dependency to its protected local-site methods, preserving verifier calls; publication is retrying the ordinary Draw build. The pinned native local-site path remains blocked until its real issuer and held-source contract are restored.
