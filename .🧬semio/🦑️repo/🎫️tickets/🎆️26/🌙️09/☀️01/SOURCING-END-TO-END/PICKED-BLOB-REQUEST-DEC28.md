# Browser picked media references, 28 December

The existing browser bounded file reader handled data URLs explicitly and interpreted every other request as text. The authored attachment choice asks for blob content, which expects a stored media descriptor. Its files were otherwise decoded as text and could not be handed to the native importer.

The blob branch now invokes the same chunked, content-checked device media ingest as the existing drop flow. The browser uses its existing IndexedDB store. The existing per-file admission checks run before any selected file is read. A cancelled operation checks its signal around ingest and EXIF extraction, and the media service writes its manifest only after the last checked chunk. Text and data URL use their existing paths.

The three focused cases exercise the actual bounded reader with its owned in-memory media interface. PNG bytes were created by pngjs from a neutral fixture and compared after storage, with the digest checked against Node crypto. The first case failed on the previous reader's text result, then all three passed. Oversize second-file admission never reads the first file. Cancellation stops before publishing the digest receipt. The browser IndexedDB route and the unmounted Sourcing attachment command remain pending the real channel-28 candidate.
