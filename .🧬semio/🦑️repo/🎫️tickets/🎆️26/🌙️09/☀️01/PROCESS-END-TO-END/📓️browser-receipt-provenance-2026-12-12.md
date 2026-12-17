# Process browser receipt provenance

The projected playground session constructs each `moduleUrl` as the role-specific module route plus its directory and `🌉️bridge.js`. Resolving `🧾️receipt.json` relative to that URL gives the matching module receipt. The current projection maps:

| Plugin | Receipt route |
| --- | --- |
| process | `/🔌️plugin-modules/🏭️process/🧾️receipt.json` |
| process-extension-concrete | `/🧩️extension-modules/🏙️process-extension-concrete/🧾️receipt.json` |
| process-extension-metal | `/🧩️extension-modules/🔩️process-extension-metal/🧾️receipt.json` |
| process-extension-robotic | `/🧩️extension-modules/🤖️process-extension-robotic/🧾️receipt.json` |
| process-extension-wood | `/🧩️extension-modules/🪓️process-extension-wood/🧾️receipt.json` |

Browser materialization inserts the canonical component receipt, sources record, descriptor, bridge and transpilation receipt into each module payload. Extension installation copies the prepared member inventory, rewriting JavaScript shim imports, while preserving the receipt. The receipt is `semio.plugin.component-receipt/v1`, with plugin/package identity, profile, target, wasm size and SHA-256, semantic descriptor SHA-256, toolchain, component `sourceTreeDigest` and `provenanceSha256`. The last two are component provenance, not the global source-cut digest. The source-cut digest selects `products/c/<sourceDigest>`; it is not exposed as such in this served receipt.

To bind a browser run to a captured cut, use the held prepared component model/completion for each of the five selected IDs under that cut, recheck its custody, and record its canonical expected receipt. Fetch each projected module receipt with a successful HTTP response, validate it with the existing canonical receipt parser and compare exact identity and receipt bytes to its held expected receipt. Verify the served module manifest's source component and descriptor bindings and hash each named served browser file against that manifest, accounting for the extension installer’s authored JavaScript rewrite. The bridge bytes cannot be proved by comparing only component wasm hashes. A trusted same-cut model/completion inventory and served file manifest must exist before this can be automated; arbitrary paths or a bare cut digest do not supply that binding. The current smoke only logs the main receipt response and does not perform this verification.

## Ticket-local verifier

`browser-verify.ts` takes an explicit managed `products/c/<64-hex-digest>` directory and browser origin. For each of the five projected routes it parses the local canonical prototype receipt, checks the local transpilation receipt and raw-component linkage, compares the served receipt bytes, and streams each manifest-listed core Wasm response sequentially against its SHA-256 and length. It does not assert JavaScript or bridge byte identity, nor interpret component provenance as the global source cut.

`browser-verify.test.ts` uses a local loopback server and the language-neutral `browser-verify-fixture.json`; successful serving passed, while modified receipt, modified Wasm and raw linkage were rejected. Before implementation it failed on the missing verifier module. Python `hashlib` independently verified the fixture SHA-256 and byte count. Both post-implementation checks passed via the repo tool launcher.

## Warm publication mode

Warm prototype modules live under the managed products root rather than a source-cut directory. Supply a separate JSON file containing exactly the five plugin IDs as keys and their 64-character lowercase raw component SHA-256 values independently obtained from the live managed linked/staged runs. The verifier validates the complete map and all five local receipt hashes before making any HTTP request, then checks the normal receipt and streaming Wasm bindings. This proves linkage to those supplied raw hashes; it does not itself authenticate how they were collected or assert a global source cut.

`repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END/browser-verify.ts' --warm '/Users/ueli/Library/Caches/semio/state/3f08bbea/b/p/m' '<ticket path to hashes.json>' 'http://127.0.0.1:<vite-port>'`

The map keys are `process`, `process-extension-concrete`, `process-extension-metal`, `process-extension-robotic`, and `process-extension-wood`. Its file must be outside the warm products directory. The captured-cut invocation remains unchanged. The loopback fixture passed matching hashes and rejected a stale hash, malformed/missing/extra map entries, altered served bytes and broken raw linkage. The test initially failed before implementation on the missing warm-map validator. No live server was accessed.

## Deriving warm hashes from managed producer runs

Create a ticket-local run-map JSON whose keys are the same five plugin IDs and whose values are their actual managed warm run directory names. The main run is `wV1x21D`; at the time of this investigation the first extension run was `wRVfe9U` and was still compiling. Fill the remaining run names from the corresponding managed pass progress; the helper fails closed if a selected pass has not completed and recorded its staged provenance.

`repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END/browser-hashes.ts' '/Users/ueli/Library/Caches/semio/state/3f08bbea/b/r/m/components/runs' '/Users/ueli/.l/3f08/c/b4a48ffd48e2' 'b4a48ffd48e287b151ca9fcbfe6467298ab7e4cc295aacdbbb92457ca53d3ccc' '<ticket run-map.json>' '<ticket 🗑️generated/hashes.json>'`

The helper requires the snapshot receipt and full digest, exact five-plugin run roster, a successful non-cancelled prototype wasm32-wasip2 provenance pass with the expected package, a matching Cargo cdylib artifact and staged component SHA, a staged file under that exact run with matching owner metadata, and the actual staged file SHA. It never reads a warm browser receipt. Output is created only after all five checks pass and refuses to overwrite a file. The actual main run smoke test passed, rejected wrong package and cut, and Python hashlib independently confirmed its 319 MB staged digest. No build or browser was started.
