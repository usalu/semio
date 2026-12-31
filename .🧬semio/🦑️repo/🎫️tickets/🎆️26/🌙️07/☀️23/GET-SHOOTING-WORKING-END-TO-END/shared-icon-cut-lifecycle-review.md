# Shared icon-cut lifecycle review

## Concrete reentrant cache-eviction issue

In `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🟦️.tsx`, the cached branch of `acquireIconCuts` calls the caller-provided progress function before incrementing `assembly.cuts.users` (lines 734–736 in the reviewed snapshot). A progress callback may synchronously start another render with `sources: []`, which is permitted by the public `readonly IconRenderInstance[]` type. With no source-loading loop iterations, that render reaches `iconAssemblyKey` without an intervening await, replaces the cached assembly and calls `retireIconCuts`. Since the original acquisition has not incremented users, retirement disposes the templates. The original acquisition then increments and returns the already disposed templates.

Reserve the exact cached object before calling external progress. If progress throws, release that reservation and perform the normal last-user retirement cleanup before rethrowing. A regression should synchronously start an empty-sources render from the cached acquisition's progress callback, then verify the original result remains valid and the old templates are disposed only after its release.

The remaining subscriber, cancellation and pending-job paths were reviewed without identifying another concrete issue in the inspected code. This note is a read-only review; no lifecycle implementation was changed.
