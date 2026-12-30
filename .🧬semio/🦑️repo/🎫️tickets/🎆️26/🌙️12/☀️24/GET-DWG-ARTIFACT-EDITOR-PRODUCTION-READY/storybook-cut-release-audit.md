# Storybook imports in descriptor-only cut

The two unresolved imports in expanded manual TypeScript linking do not establish an active finite browser release failure. The captured cut omits .storybook, while the general checkout snapshot policy lists .storybook among roots. The manual check linked additional repository tooling entrypoints against this descriptor-only cut.

The finite prepared playground owner calls preflightOwnedPlaygroundSourceOverlayV1 before production and then launches the overlay-owned script under the captured root (commands/dev/playground/prepared/🟦️.ts:95–103, 121–143; commands/dev/cut/🟦️.ts:271–286). That preflight verifies snapshot identity, authenticated rows, projected paths, directories and symlink targets; it does not resolve TypeScript imports (cut/overlay/preflight/🟦️.ts:58 onwards).

The imports reported in Storybook engine preparation and Storybook freshness are dynamic. The engine descendant selector returns before resolving the Storybook scope unless the request is a Storybook command (build/storybook/preparation/engines/🟦️.ts:17–19, 29–46); freshness resolves it only in checkStorybookFreshness (commands/verify/storybook-freshness/🟦️.ts:17–18). The dev router has a similar import inside parseStorybookSegments for Storybook only (commands/dev/🟦️.ts:199–238). The Vite release config uses its own build owners and browser entry, with no direct Storybook import (os/dev/builder/vite/📦️release.ts).

No release-route source correction is supported by this bounded static evidence. Restrict the manual link check to actual release entrypoints or use a cut containing its requested tooling dependencies when checking those entrypoints. This is not a successful Vite build or a proof of all transitive release dependencies.
