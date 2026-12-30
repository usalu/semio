# WebP orientation owner restoration

Restored the missing picture-import owner from the existing caller and tests. The RIFF parser reads bounded Blob slices, observes the declared RIFF and EXIF extents, skips chunk payloads including odd padding, handles both TIFF endiannesses, and defaults malformed or absent orientation to 1. Canvas transforms cover all eight EXIF orientations. The exact previously missing source was not recovered; this is a reconstruction from the current contract.

The managed Bun picture-import suite passes 16 tests, and standalone strict TypeScript passes. The neutral 2×3 RGBA sprite and malformed RIFF fixture passes nine tests / 35 assertions against sharp as an independent orientation oracle. Managed Chromium and WebKit sprite test startup was attempted but both Playwright browser executables were missing, so no browser-canvas result is claimed. No Paint caller files were modified.
