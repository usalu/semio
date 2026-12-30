# Library file export review

The Library row Save invokes `library.file` against the stored archive, then offers the `.semio-document` file through the browser file port. `library.file` reads a stored backup, includes each unique referenced blob, and fails rather than silently exporting if a referenced blob is absent. Cancellation is checked throughout reading. This review found no reproducible export defect; it is not a browser round trip. Existing managed sessions 8441, 84657 and 98940 remain alive and waiting for host recovery/capacity, with no terminal result at this check.
