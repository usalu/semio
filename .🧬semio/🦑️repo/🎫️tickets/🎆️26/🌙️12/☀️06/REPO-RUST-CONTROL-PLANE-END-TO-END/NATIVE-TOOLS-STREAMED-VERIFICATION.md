# Stream native tool pin verification

The native toolchain policy currently declares 50 platform archive rows. The largest pinned archive is 89,454,352 bytes, and the previous implementation read the whole archive into memory before hashing it. It also read each installed executable into memory in one operation. Policy sizes and receipts remain the verification inputs.

The native provisioning library now hashes through the repository's incremental SHA-256 implementation with a 64 KiB buffer. Archive verification reads at most the pinned byte count plus one, then requires the exact size and digest before unpacking. Receipt creation and receipt reuse use the same chunked reader. They can stop at a chunk boundary, including the reuse path for already prepared tools. The dependency on the statute owner was replaced with the existing internal hash package.

The added neutral fixture covers empty input, SHA-256 padding boundaries, the 64 KiB read boundary, and multi-chunk input. Python hashlib matched all seven digests `20261216T080344153Z-72725-0ai4s1`. The Rust test failed against the original whole-file contract `20261216T080152769Z-69733-kxu5we`. The updated package passed all seven tests through a normal Repo capacity grant `20261216T080344350Z-72739-q3u80i`, including cancellation after one chunk, rejection before unpacking of a size-mismatched archive, actual local tar extraction, byte tamper refusal, and repeat installation. The existing independent toolchain oracle now receives the full authored fixture after an older test omitted its required oracle rows.

This qualifies the reusable native provisioning library. The current public `repo tools setup toolchains` route still uses the managed owner for tool storage allocation, locking, and tool-specific resolver contracts.

## Public managed receipt path

The public setup owner's TypeScript archive downloader already streamed the network body. Its executable receipt creation and reuse used whole executable reads. The existing public implementation now uses 64 KiB reads for those two paths and propagates aborts into receipt validation. This is separate from the Rust package's archive read and preserves the existing setup owner and store authorization. It was added after the release cut started.

The new shared-fixture test reproduced a pre-cancelled reuse that incorrectly returned success `20261216T081024668Z-84518-xll52a`. All 19 Bun provisioning tests passed after correction `20261216T081054788Z-85956-hru5gf`. The suite covers all seven shared digests, cancellation of an existing install, two real archive formats, same-pin concurrent publishers, retained download reuse, and byte tamper refusal. The installed native public `repo tools verify go` separately confirmed the local pinned Go 1.26.9. It waited more than a minute for ordinary Warden admission before the probe.

## Cancellation in extracted-tree validation

The managed setup path previously returned success if its caller cancelled while asynchronous directory enumeration was in flight. A shared fixture counts three files and two directory entries and triggers an abort during verification. The original managed implementation returned success in the fixture `20261216T085722827Z-58827-y0x0tx`. The repaired implementation propagated the caller's exact abort reason. Rust now checks cancellation while opening directories and traversing entries, and returns a refusal at the traversal boundary. Python independently counted five fixture entries with `os.walk` `20261216T090057892Z-62788-ccodrv`. All 20 managed Bun cases passed with 110 assertions `20261216T090109103Z-62991-y4c3yh`, and the eight native Rust cases passed against the active managed dependencies after an ordinary 768 MB Warden grant `20261216T090614192Z-69798-03wycz`.

This cancellation change followed the `39c037a69e1d` release capture.

## Owned version and extractor processes

The native version probe returned success with oversized diagnostic output and had no in-flight cancellation check. The new neutral fixture failed against the original implementation `20261216T090918872Z-74090-biouiz`. The repaired native port uses the existing process owner for downloads, extraction, and version capture. Version output is capped at 64 KiB and 256 lines, matching the maximum of the managed setup port's output grant. Cancellation reaches the owned process tree and is reported after settlement. No new external dependency was added.

The Rust native-tools suite passed nine tests, with the nested fixture entry intentionally skipped by the top-level test runner `20261216T091905331Z-4495-1z3b4r`. The actual version test launched that entry as a child for compact output, overflow, and cancellation after a physical start marker. Python independently produced all three outcomes at the same byte boundary `20261216T092807250Z-29571-chc7uo`. The public setup command continues to use its managed tooling-store owner.

## Bounded archive identity receipts

The authored toolchain policy limits archive receipts to 65,536 bytes. Both implementations open and read the receipt under a stable file identity, accept an ordinary valid receipt at the boundary, and decline a valid document one byte above it. The Rust implementation uses the existing anchored workspace reader. TypeScript verifies the opened descriptor and its metadata around the exact-size bounded read.

The original TypeScript and Rust routes accepted the oversized fixture `20261216T093853177Z-54589-2ywzwo`, `20261216T093853162Z-54590-dfovks`. Python reproduced both byte-boundary outcomes independently `20261216T093906139Z-55231-0gleek`. The complete affected suites passed with 21 TypeScript tests and 112 assertions `20261216T094602442Z-84551-zvzel1`, and 10 Rust tests plus one intentional nested-fixture skip `20261216T094602456Z-84550-ii7sza`.
