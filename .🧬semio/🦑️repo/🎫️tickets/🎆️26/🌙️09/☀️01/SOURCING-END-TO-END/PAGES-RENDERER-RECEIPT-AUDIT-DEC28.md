# Pages renderer and receipt audit

Read-only source trace; no browser, compiler, or product edits. Shared source is changing concurrently.

## Managed route

The root browser-site owner (🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📜️script.ts:5–16) builds when --build is set and then publishes. Its buildLocalSiteV1 invokes LocalSiteSessionScript for the selected variant, then LocalSiteBuildScript with [variant, react, release] (🌐️site/🟦️.ts:52–69). Publication holds the release artifact os-dev:local-site:<variant>:react (same file :72–93). Graph inference likewise generates only build-local-site-<variant>-react-release and runs distribution with react release (🏗️build/🕸️graph/📥️inference/🎮️playground-targets/🟨️.mjs:366–368). This says what this managed Pages route packages, not that WGPU or native are absent from other playground targets.

pages-smoke.mjs:643–670 verifies one captured release directory in order: catalogue, decoder assets, desktop, phone, tablet, graphics-disabled desktop, then unchanged bytes before the receipt write. The device profiles change viewport, touch and graphics flags; they do not choose a different renderer. The graphics fallback explicitly tests WebGL 2 unavailable (pages-smoke.mjs:498–510). No WGPU run is included in this receipt.

## Production receipt and known gap

The desktop journey runs in order stock Details, photo caption, photo upload and camera add/edit/remove, placement, stock CSV, then photo preview (pages-smoke.mjs:579–595). Stock CSV is known unmounted. I cannot prove an earlier deterministic failure in the current shared source without executing the packaged candidate: previous Details and mutation audit documents are stale, because the current sourcing-app/🦀️.rs:316–324 now mounts fields, attachment controls and photo editor, and the mutation aggregate now includes object values and availability. Earlier locked-photo report is also stale at the producer: photos/🦀️.rs:54 now emits pickWhenLocked=true. These changes do not constitute evidence of a passing receipt. The source order is not a forecast of the first observed failure.

A separate confirmed release capability gap remains: mounted photo camera-controls/🦀️.rs:7–34 exposes add/remove and numeric camera controls but no use-current-preview-camera button. The button appears only in the separately authored details/🦀️.rs:218–220,269, not the mounted camera-controls renderer. In addition, the subject camera command is unregistered, as documented in CAMERA-GUEST-ROUTE-AUDIT-DEC28.md. The Pages photo-upload check (pages-photo-preview.mjs:138–162) tests add, lens change and remove, not copying the current preview camera. Consequently the existing production receipt can pass without verifying that requested calibration capability. Add a mounted bilingual acceptance step to orbit the preview, invoke the copy action, and compare the persisted camera pose, including stale-subject and reload behavior.
