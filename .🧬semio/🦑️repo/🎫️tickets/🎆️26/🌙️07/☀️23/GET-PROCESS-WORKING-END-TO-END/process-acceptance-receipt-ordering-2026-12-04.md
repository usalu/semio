# Process acceptance receipt ordering

The mounted Viewer reader now waits for the native producer’s `complete status=0` marker before opening `viewer.json`. The real producer writes its report and finishes the archive preflight before writing the marker. In a reproduction with a partially written JSON file, the old reader raised a JSON parse error. The new reader waits through both the partial and the complete uncommitted report, refuses a failed producer and verifies both archives and their JSON after success. All four Viewer controller tests and the independent mounted receipt validator passed.

The cold controller now rereads the component-pair receipt after it observes the publication controller’s terminal marker. A deterministic filesystem interleaving reproduced a false failure when publication and the grouped Firefox terminal marker appeared after the first receipt read. The new reader accepts the completed pair and still fails immediately if the controller ended without publication. All seven candidate custody tests passed.

The three replacement V9 companion controllers took custody while publication and native Viewer remained pending. The Viewer, Chromium and cold replacements held live claims under the `-receipt` tags. The superseded processes had no children and were stopped only after verifying their replacements. Compilation, source capture custody, grouped Firefox ownership, native archives and the dev launcher continued in their original sessions. These checks cover receipt handling. The actual browser and cold outcomes still require the published pair.


## Cold law capacity wait expired

The retained V9 cold controller recorded cold-laws status=1 and an empty law list. The managed child timed out after 3,600 seconds, with its last reported stage at door.capacity. No matching native test child remained after the controller exited. The same candidate is now queued under full-d1204-cold-mesh-v9-admitted, with a 43,200-second owned command budget. Both genuine cold application laws and the exact custody checks are still required.
