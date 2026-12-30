# Selected photo publication bounds

Opening a photo with many measurements used to build every overlay first and then truncate the list. When the original image exceeded the publication budget, each resolution attempt reopened the durable image, rebuilt those overlays and serialized the combined payload before checking its length.

The Frames surface now opens the selected original once per render. It collects at most 1,000 overlay records in the existing order, serializes them once, and assembles only payloads that fit the byte limit. An image variant is prepared at most once in a render and rejected variants are discarded. The image retains its original canvas bounds and the admitted overlay prefix retains its ordering. The original image and each attempted downscale still use synchronous codecs. Motion trails may still read their complete capture history when finding the visible prefix.

The neutral suite now covers five cases, including a large photograph with observations. It verifies the first record is still the photograph and the following observation records form an ordered, bounded prefix. The independent pngjs implementation passed all five budget and dimensions cases. Rust syntax parsing passed the two changed files. The Rust suite and browser measurement remain pending the native and browser builds.

At 21:11 UTC the host showed 7.85 GiB free, below the browser release admission threshold. The locked native model check was still progressing through Store dependencies with no errors in its log. The Pages directory retains the previous candidate.

The fleet listed recent readiness records, but a release-component request pinned to g1-m03 was refused because its scheduler status was unavailable. The supported unreferenced-store preview found zero eligible objects. The cache deduplication preview likewise offered zero bytes. Neither touched live work.
The products-partition collector preview found zero eligible entries through the local cache command. The worker-side partition preview is still queued as request 571cd0ec7d56. A local host report matched 8 GiB rounded free and zero registered remote execution slots.

At 21:19 UTC the native run compiled the Remodel model library and reached its paged-snapshot test. It exited on one fixture-only error: the fixture unwrapped the infallible encoder’s byte vector. That call was corrected and the locked check restarted as tool session 22138.

To recover space for native validation, the old private browser snapshot’s extracted Cargo registry source was retired after taking both Cargo cache locks non-blockingly and checking for holders. All 823 corresponding crate archives were preserved and can regenerate the extracted files. Measured host free space increased by 1,054,760,960 bytes to 9,093,701,632 bytes. The browser release remains below its admission requirement. The Pages directory was untouched.
The corrected paged-snapshot test target passed locked native typechecking. Cargo reported the dev profile finished in 8.01 seconds after admission. The Editor and Editor Surfaces test targets are queued together under tool session 73521. Typechecking confirms signatures and dependencies; the native assertions and browser journeys still need to run.
The browser pose journey also verifies coordinate editing directly in Frames after initializing an unplaced shot. It checks the published coordinate before clearing the pose and invoking Undo. The journey passes a syntax check. The Editor and Editor Surfaces native check was admitted and began compiling at 21:24 UTC.
