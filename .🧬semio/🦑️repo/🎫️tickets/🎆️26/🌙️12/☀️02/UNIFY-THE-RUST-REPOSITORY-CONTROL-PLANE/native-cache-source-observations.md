# Native Cache Source Observations

Ordinary Semio builds now use the Rust physical source reader when a cache input batch has at least 256 paths. The scheduler still uses the declared glob inputs and its existing Git or filesystem inventory. A run reuses overlapping file digests across tasks and admits one batch of up to 1,024 paths at a time. Rust hashes at most four files concurrently. The smaller-batch path and deferred individual files use the existing stream reader with the same four-reader limit.

The reader opens an anchored workspace handle, refuses link traversal, and checks file extent and identity against a fresh path lookup before returning a digest. A changed source invalidates the batch and returns `SourceDigestChangedV1` to its caller. The caller can recover under its existing scope. Paths that could not be qualified as portable bounded regular files keep the original caller’s read behavior. The owned process receives an explicit working directory and no write access through its request. Snapshot callers can reuse the same `createNativeSourceDigestReaderV1` factory, supplying their authenticated executable and the physical root to read.

## Public Cache Reuse

The public Rust CLI ran with 385 cache input files, including 384 Unicode filenames, in a sealed private build graph. It reported one native physical input observation per Rust invocation. The retained Go and TypeScript frontend restored the same prerequisite and dependent actions from the Rust writer. A content change rebuilt both through the retained frontend, and the Rust reader restored those new actions. The final public fixture passed 30 assertions.

## Portability, Bounds and Timing

The isolated physical workspace suite passed 54 Rust tests, including a file changed during an anchored read. The Bun, Ajv, physical worker and existing scheduler suites passed 42 tests and 376 assertions. The worker fixture verified literal bytes, refused paths, unchanged digests, in-flight change refusal and cancellation of an outstanding request. The scheduler fixture drove 1,027 unique paths with overlapping task requests and verified the serialized batch ceiling and reuse. The complete Rust CLI cross-check passed for `x86_64-pc-windows-gnu`.

Uncontended 384-file samples on macOS were 16–36 ms for the native child including its transport and 12–24 ms for the former unbounded stream fan-out. A separate 64-descriptor process fixture completed all 1,024 observations in both implementations. The measurements support the reader bound and file identity validation. The measured latency ranges overlap. The native threshold avoids a child launch for small batches. [Descriptor ceiling fixture](verify-source-digest-fd.py)
