# Detached uploader working directory

The detached unit-cache uploader now starts in `node:os` `tmpdir()` instead of its cache root, so its working directory does not retain the mounted Rust cache image. Its explicit `--root` argument and detached process options are unchanged; the options helper no longer takes the unused root argument.

The existing cwd law was changed first and failed against the previous implementation. After the change, `SEMIO_SOURCE_SNAPSHOT_MODE=off repo test-file --language=en` on the uploader test file passed all 15 tests and 245 assertions. No process signals or image maintenance were performed.
