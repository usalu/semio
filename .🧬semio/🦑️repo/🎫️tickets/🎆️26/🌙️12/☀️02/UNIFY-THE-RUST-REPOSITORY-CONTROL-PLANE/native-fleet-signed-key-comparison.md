# Native signed fleet key comparison

The follow-up performance work optimized the worker and kept the retained reader as the public default. [Signed fleet key performance](./native-fleet-key-performance.md)

Fleet status now uses the existing Rust report worker to verify and compare the key samples advertised by the signed scheduler. The existing scheduler endpoint, cache credential, audience, HTTP fetch and response-size rules remain in charge. The command sends the worker the scheduler's digest references followed by their original bytes. It streams with backpressure, asks each digest once with up to eight concurrent fetches, and reuses the bounded response bytes if the native worker is unavailable. The network timeout still permits complete responses that arrived early to contribute before the original fleet reader deadline.

Rust checks that each body corresponds to an advertised digest and matches the actual closed key sample schema. It joins duplicate advertisers, compares digests without retaining paths, and returns a schema-checked result after the complete stream terminator. It refuses duplicate or unsolicited frames, over-limit headers or bodies, truncated streams and trailing input. The private native aperture handles up to 32 distinct blobs at the existing one-mebibyte bound. Larger eligible scheduler responses use the existing signed reader. No manifest or lock changes were needed for the key comparison.

## Verification

- Ten key tests passed with 67 expectations against the focused optimized native worker. They cover the shared neutral corpus, retained TypeScript equivalence, SQLite counting, independent Ajv frame validation, discarded invalid and forged content, concurrent response bounds, shared digest identity, duplicate and unbound frames, exact stream settlement, held network results and cancellation. The existing authenticated cache server fixture published genuine sample blobs and supplied them to the new worker over its normal authorized response path.
- Three existing worker report tests passed with 916 expectations against the same executable. They covered byte-for-byte JSON and localized text, source diagnostics and the five-second input watchdog. The optimized worker SHA-256 is `f59c7d9d4231c54c56b9bd66b336663adfa0327e30bffa4370b2689dd4adc02c`.
- The offline locked MSVC unit graph and physical source audit passed with the conventional build script entry. The report library used four files, 39,583 source bytes and 417 active lines. Its build script used four files and 197,112 bytes. The CLI with cached compiler outputs used 184 files and 17,813 active lines. Both packages stayed within their existing source limits.

## Live signed observations and timing

Six alternating public commands through the standalone seed completed with the same live signed key projection. The scheduler advertised one publisher whose valid cache object could be read, with zero common units or differences. The three debug-native runs all recorded the accepted marker. Retained wall times were 536–797 ms and debug-native wall times were 1,732–1,943 ms. The focused worker was explicitly test-bound. The full frontend was not relinked here.

An independent signed read fetched a 1,046,487-byte valid object from 17 advertised digests. Three repetitions on the very same held bytes removed network timing from the measurement. The retained path took 5–8 ms. Focused debug Rust took 1,445–1,639 ms and optimized Rust took 121–463 ms, including subprocess startup. The full native schema validator admits the same body but costs more than the retained computation. The current frame avoids JSON re-encoding the body; reducing schema validation cost on repeated digest patterns remains open.

A subsequent six-command optimized public series also completed. The signed cache produced no readable sample in that series. Both implementations omitted the key comparison, and all three optimized-worker runs recorded the accepted marker. Those wall times do not establish performance on populated data.

[Signed live replay](./measure-signed-key-native.ts) · [Public command comparison](./verify-signed-key-public.py) · [Focused native compilation](./compile-fleet-key-samples.py)
