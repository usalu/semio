# Browser file selection and framing

The Document Library passes its operation's AbortSignal to the real file
chooser adapter. Retiring the library settles its promise immediately, drops a
late native chooser result before getFile or byte reading, detaches the
fallback input's handlers, and aborts a live FileReader. Native browser
dismissal still returns null. A runtime without FileReader uses arrayBuffer
and the cancellation fence prevents late delivery. A browser-owned native
chooser can remain on screen until the browser or user dismisses it.

Three neutral lifecycle cases failed before the change (before chooser,
while chooser is pending and while reading). The seven picker tests now pass,
including a third-party jsdom FileReader that was first checked for normal
content delivery and then observed to enter DONE with no bytes after abort.
The authored Chromium download and upload journey passed and the adapter's
strict TypeScript check passed.

The BrowserLibrary length field previously decoded through a UTF-8 decoder
that silently removes a leading byte-order mark. The complete file with a
BOM before the declared decimal extent passed the former reader. The decoder
now preserves that mark for the canonical parsers to reject, including in the
JSON header. The length delimiter search examines at most 17 bytes, including
the newline after up to 16 safe-integer digits. Python's standard JSON and
regex implementations independently checked baseline, both BOM placements,
and eleven invalid decimal fields.
