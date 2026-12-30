# Bounded GIF import inspection

December 27, 2026

Before choosing whether to resize an oversized GIF, Note now scans its frame descriptors in file slices of at most 64 KiB. It skips GIF payload sub-blocks with the same parser used for in-memory checks and stops after the second image descriptor. Cancellation ends the inspection between slices. A still GIF can continue to the existing raster fitting codec. An oversized animation is refused intact.

The shared fixture contains a longer GIF comment with one or two valid frames after it. The pre-change implementation failed on the test that disallows a whole-file read in 20261227T042324506Z-86075-qeae9c. The updated focused canvas, math and import suites passed all 32 tests in 20261227T042402361Z-90594-zbhntr. The fixture also cancels after the first slice and asserts that no second read begins. ImageIO independently identified one frame in 179,238 bytes and two frames in 179,253 bytes in 20261227T042431796Z-93243-q8qspd. The updated GIF intake still needs the browser candidate to complete release qualification.

## Import ownership around asynchronous preparation

The canvas now binds a prepared file to its exact active import and document identity. Starting a new file import, changing documents or unmounting cancels the previous preparation. The renderer rechecks ownership before publishing the edit or changing the progress notice. The mounted regression resumed a prepared Markdown file immediately before a second drop, and then repeated the case across a canvas document change. The original handler published the replaced file in 20261227T042559914Z-98439-4c4afo. The final focused run passed 33 tests in 20261227T042822640Z-6063-694qw7.

Cancelling an oversized SVG import now settles the import even while browser decoding or encoding is pending. The renderer releases the temporary object URL and detaches the image source. The existing raster codec is not invoked after that cancellation. The mounted regression previously timed out waiting for the import to settle in 20261227T043939139Z-16855-zs24lm. All 34 focused tests passed in 20261227T044006201Z-19603-m382z3. Browser codec cancellation itself is not part of this source-only test.
