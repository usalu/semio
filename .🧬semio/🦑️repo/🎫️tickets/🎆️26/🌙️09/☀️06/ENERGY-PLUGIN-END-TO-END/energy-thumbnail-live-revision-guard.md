# Live thumbnail revision guard

Document activation now connects the browser thumbnail keeper to the shell and seeds a job for the stored head. Before invoking the live media exporter it captures the shell's admitted content revision; it checks that capture before dispatch, on completion, and before the existing saved-head compare-and-store. A new saved revision aborts an older job. No picture is kept when a revision cannot be captured, changes, or the job is cancelled.

The scheduler tests pass three Bun cases, including the neutral revision-guard fixture; Ajv independently validates the fixture's expected acceptance rule. The existing browser authority CAS still supplies the final saved-head check.

This remains a live export. The captured content revision is not proved to identify the saved archive, so this does not establish immutable snapshot rendering or guarantee pixel-to-archive identity. Native and browser rendering proof remain outstanding. The repo typecheck was cancelled after several minutes of waiting (blocker g1-m15-636); TypeScript transpilation of the integration files passed, but does not check types.

Energy's editor implements neither io nor media_ports nor export_media. Its editor trait defaults to no io and no ports; the wrapper forwards those defaults. The generic tracker selects only an explicit twoD output, so this change does not yet produce Energy thumbnails. World3dHost's browser picture route captures the mounted canvas for a download request and has no saved-head/CAS delivery or immutable archive input. The library displays previously stored thumbnail bytes or an empty cell; existing records do not establish their rendering provenance. Adding a declared output without a producer would not implement this route.
