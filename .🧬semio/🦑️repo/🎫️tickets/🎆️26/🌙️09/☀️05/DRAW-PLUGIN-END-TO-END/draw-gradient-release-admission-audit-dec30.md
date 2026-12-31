# Gradient release admission audit — 2026-12-30

Read-only source and live repo status audit; no build, browser launch or production source edit.

The pinned Pages acceptance runner enumerates tabHandover, mobileTouch, keyboardShapeModifiers (en/de) and clipboardSource (en/de), but does not invoke gradientHandles. The production journey exists in ✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs, and the earlier gradient-context-journeys.md evidence concerns a p1 preview. A passing pinned acceptance therefore would not establish gradient-handle behavior in the release candidate. Add gradientHandles in both locales to the existing pinned runner when gradient coverage is required; run the resulting case on the verified candidate. This is an acceptance coverage blocker, not proof of a runtime gradient failure.

The live capacity snapshot at 18:58 UTC reported 4,040 MB available, 2,457 MB floor and −925 MB headroom after reservations, with nine waiting requests. Lease admission reported a cargo request PID 66038 needing 4,865 MB queued behind earlier requests. The scheduler separately reported two queued Draw test jobs and several long-running jobs; these are snapshots, and no conclusion about their process liveness follows merely from elapsed time. The admission state must be rechecked when deciding next actions.
