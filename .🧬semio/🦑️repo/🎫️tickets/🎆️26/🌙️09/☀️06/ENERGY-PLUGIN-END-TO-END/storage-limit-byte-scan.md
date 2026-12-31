# Browser storage-limit byte scan

The mounted `beyondStorageV1` in `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🧱️readable/🟦️.ts` scans bytes for the existing operation-ordinal limit without constructing an archive-sized string. The byte-size check and frame inspection are unchanged. This does not resolve or alter the separate typed false-positive or change admission policy.

## Equivalence

The previous code converted each byte directly with `String.fromCharCode`, not UTF-8 decoding, and searched `/edit-[0-9a-f]{16}#(\d+)/g`. Every constituent of that pattern is ASCII, so matching the same byte values preserves its character semantics, including malformed UTF-8 and non-ASCII digits. The scanner validates the exact lowercase prefix, sixteen hex bytes, separator, and subsequent ASCII digits. While the running number is below 65536 it is exactly representable; once it reaches that threshold, additional decimal digits cannot make it smaller. This also covers arbitrary leading zeros and numbers too large for JavaScript Number. A valid match cannot contain a second `edit-` start in its hexadecimal or decimal portions, so considering every start preserves the prior global-regex decision. The unchanged frame check runs if no ordinal exceeds the bound.

## Evidence

The existing registered Bun test `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧱️storage-limit/🧪️tests/🟦️.ts` loads the adjacent language-neutral `readable-byte-scan.json` fixture (21 cases). It compares the product against the previous JavaScript regex and an independently formulated Ajv JSON Schema pattern. Coverage includes 5000 seeded mixed byte arrays, chunk-boundary positions, nonzero subarray offsets, and all single-byte substitutions of an over-limit token. A 2 MiB input test instruments `String.fromCharCode` to detect the old full input conversion; it is not a peak-memory benchmark. Existing frame and replay tests remain in the suite.

Before the source change, run `20261230T173016361Z-7090-vpdnro` passed both equivalence tests and failed the new allocation regression: all 2097152 bytes were converted. After the change, targeted run `20261230T173204942Z-12247-k38e0i` passed 12 tests and 23964 assertions through `repo tools exec --light bun -- test` on that exact file. No browser, component build, Cargo, or peak-memory benchmark was run.

The current mounted browser-store consumers passed a separate 54-test, 280-assertion batch in `20261230T173634988Z-24923-768482`. The five focused files cover the archive lane, writer and recovery custody, exact saved-copy selection, transactional file import and English and German notices. These tests run against the real browser-store source with in-memory test custody and do not establish full candidate-browser behavior.

## Local timing sample

The benchmark loads the prior string-scanning implementation directly from the managed e4 source cut and compares its result with the mounted function. For each synthetic 1 MiB input it alternates order over 13 measured samples after three warm-ups. Median elapsed time in local Bun changed from 8.53 to 0.036 ms for all-zero bytes, 9.08 to 7.09 ms for a dense prefix byte, and 8.70 to 0.026 ms for a threshold marker at the end. Three input decisions matched in every sample. Exact command evidence is run `20261230T173924018Z-31938-vqnh3v`. This is a local synthetic function measurement. Browser responsiveness on a real model remains a candidate gate. [Benchmark source](storage-limit-byte-benchmark.ts)

## Dense archive prefixes

The mounted scanner now batches nearby candidate prefixes into short byte windows and uses the native search to skip sparse spans between windows. This avoids one built-in search invocation for every candidate prefix in dense input. It preserves the exact ordinal predicate and leaves frame checks and typed admission policy unchanged.

A neutral 65,536-byte fixture covers dense misses, the two ordinal boundaries, clustered starts across the scan window and a valid token ending at the last byte. The independent Ajv regex still agrees on every result. An instrumented 65,536-byte miss made 65,516 native searches before the change (`20261230T180120084Z-97310-wiu3rb`), exceeding the fixture's 1,024 limit. The current storage suite passed 13 tests and 23,982 assertions in `20261230T180145120Z-98939-zdn6zk`, and the five direct store consumers passed 54 tests in `20261230T180208750Z-590-ynz4to`.

The local Bun median for the synthetic 1 MiB dense input fell from 6.96 ms before batching (`20261230T180036995Z-94745-9myiqj`) to 0.87 ms afterward (`20261230T180149570Z-99220-wbr6w5`). The other two synthetic cases remain below 0.04 ms in both runs. These are isolated function timings without real browser or drawing latency claims.
