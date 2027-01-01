# Pending still orientation

Restored the missing renderer dependency by parsing JPEG APP1 EXIF from the existing bounded header with the shared EXIF reader. The operation performs no extra file reads and checks ownership before and after the asynchronous parser. Non-JPEG and incomplete headers fall back to the existing preview behavior.

Added a language-neutral orientation fixture and a focused sharp metadata oracle test covering all eight orientations, cancellation, and truncated or non-JPEG input. The combined new JPEG and peer WebP tests passed 17 cases and 52 assertions (receipt 20270101T133050344Z-98660-ip88ri).

Restored the missing bitmap-sizing.json required by pending-size.test.ts. Sharp independently confirmed the 1600 × 1200 JPEG has orientation 6 and that the upright 1200 × 1600 image resizes to 768 × 1024; the encoded fixture is 12,207 bytes, below the header bound. The scoped repo test-file run was cancelled after the capacity gate reported critical host memory and swapping; it did not run (receipt 20270101T133448666Z-8011-vk18r3).
