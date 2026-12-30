# Live editor correctness follow-up

Read-only review of the shipped package import and editor Open path, 2026-12-30. No build, browser, or native test was run.

The current path was checked for an unreported missing-texture failure: scene-assembly/package/🦀️.rs:178–186 leaves an unresolved external image URI, while the editor import's required-buffer check in ✏️editor/🎮️commands/📥️import/🦀️.rs:174–185 checks buffers only. However scene-assembly/🦀️.rs:375–389 emits an unreadable-image finding when image bytes cannot be retrieved. Therefore absence of an import refusal alone does not establish a silent user-facing error; rejecting or changing this path without checking the mounted findings surface and intended external-resource semantics would be speculative. No new correctness defect is claimed from this review.

A discriminating future browser check could open a valid textured glTF without its relative image, inspect the actual findings surface and compare with opening the same manifest plus sidecar. It must distinguish an intentional diagnostic from an undisclosed rendering failure. The current review did not execute that fixture. Running release/native capacity handles was outside this read-only source review; no status is inferred.

## Mounted regression added

The Pages smoke now opens a loose textured document and its two geometry resources without the referenced image. It waits for the document and a rendered mesh, opens the Findings tab, and requires the visible unreadable-image message. It then opens the complete package, requires the warning to clear, and checks exported geometry and exact texture bytes. This uses the same mixed ZIP/loose fixture as the root selection test.

FFlate independently decoded both packages. The Khronos validator accepted the complete package and reported exactly one error for the incomplete package, at the image URI. The offline archive-input command passed. The mounted browser assertions still require the verified candidate.
