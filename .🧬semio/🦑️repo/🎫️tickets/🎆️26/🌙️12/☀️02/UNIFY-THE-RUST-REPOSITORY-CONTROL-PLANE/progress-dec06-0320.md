# Rust control plane checkpoint, 03:20 CET on 6 December

## What changed

One frozen macOS CLI (`325b51918101`) qualified three independent changes. Pin inventories keep one physical checkout across replacements and passed comparisons for all 36 live tools in both languages. A previously script-backed current project read now returns the same JSON and stale notice in 0.96–1.09 seconds against 5.17–6.53 seconds on the previous CLI. A marked-store `tools verify go` now checks the provisioned Go and gofmt receipts, runs Go under a real capacity grant, and reports its own native runtime. The observed English/German native samples were 0.54/0.62 seconds against 34.79/25.26 seconds through the script. The Go proof included 13 public cases, output bounds, child signals and an inherited 640 MB booking. These timings come from one comparison pair per language on this machine.

- [Held checkout and public inventory verification](tool-pin-checkout-identity.md)
- [Current project read and cancellation](native-stale-current-project.md)
- [Native Go verification](native-go-public-verification.md)
- [Physical record length fix](native-held-workspace-record-length.md)

## Risks and forecast

The older sealed release remained active at 03:13, with 371 of 458 build events and zero compiler errors. The release owner revised its estimated finish to about 03:31–03:38 CET based on the most recent compilation rate. Its final link and the release of the current source revision were still outstanding at this checkpoint. The complete Rust migration has open graph, provisioning, verifier and platform-specific custody paths.

The Windows fleet request returned no ready checkout for the requested target. The local fallback produced and checked an AMD64 Windows PE test program. Both physical-checkout and opened-record regressions ran in a real Linux guest. A separate request to run the physical workspace tests on Linux x64 encountered an HTTP 503 from the fleet content store. Its status supplies no x64 runtime result.

## Parallel work and build pressure

The release image had 816 MB free while the host backing volume had 3.45 GB. Reclaiming rebuildable idle ticket increments under exclusive profile locks freed about 2.75 GB of allocated cache on macOS and Linux. The release owner then saw its image free space increase to 3.76 GB. A separate locked Windows GNU cache retirement freed another 546 MB of allocated cache. Existing frozen binaries and their qualification results were retained. Graph and Go verification reused the same CLI build, avoiding two more links.

The next graph task covers native file reports after implementation drift. The next tool task generalizes native version verification across provisioned executables with the same authority. Each needs a real public baseline, test data for cancellation or failure, and qualification against a frozen executable.

## Inventory response time

The follow-up CLI `799562d4aabc` streams inventory output. Across English and German text and JSON, median first-byte latency fell from 18.43–32.75 ms to 11.11–18.78 ms in the measured cases. The full bytes remained identical. The matching closed-pipe, source-budget, and package tests passed. [Measurements and fixture](streaming-tool-inventory.md)
