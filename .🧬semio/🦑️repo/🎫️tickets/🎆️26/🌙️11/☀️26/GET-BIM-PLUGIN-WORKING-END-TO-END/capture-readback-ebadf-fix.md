# Capture readback EBADF fix

- Cause: `withArtifactSourceCaptureV1` opened targets with `"wx"` (write-only) and `durableArtifactDefectV1` reads back through that handle, giving EBADF on every capture.
- Fix: open with `"wx+"` in `📤️publication/📥️sources/📦️capture/🟦️.ts`.
- Audit: the only other write-open in publication is the `.semio-artifact.json` manifest writer (`"wx"`), which never reads through its handle. All other opens are `O_RDONLY`/`"r"`.
- Regression test: `📥️sources/🧪️tests/🟦️.ts` "capture reads back every written file through its own read-write handle", fixture `captureReadback` in `🧪️tests/🔣️.json` (text and binary file, bytes and sha256 checked). Verified failing against a temporary copy of the capture module with `"wx"`, passing with `"wx+"`; the temporary copy was removed.
