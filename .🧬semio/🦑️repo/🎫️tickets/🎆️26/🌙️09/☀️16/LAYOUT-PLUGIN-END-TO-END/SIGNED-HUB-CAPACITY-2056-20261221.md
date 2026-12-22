# Signed Hub capacity: cut 2056b43319f9

The signed scenario builds `os-hub` under the exact held snapshot through `withBuiltLocalHubHostV1`, then checks the captured producer observation and held publication agree. Its Hub release profile is native optimization 3, no debug, no LTO and no incremental compilation; the explicit `semio-hub` package override uses eight codegen units. It is not the Wasm component-lean policy.

The `os_hub` finalLinks row records a 9,436 MB peak and 9,531 MB allowance under historical release+cgu-8. In this cut the actual broker prediction does not directly consume that row: it uses the matching effective LTO/CGU trusted history; absent matching history, a primary native bin without a recorded unitPeakClasses entry takes at least the 4,096 MB final budget. The row alone cannot prove its next request, and the historical peak remains a material warning. Native final links are not eligible for serial down-pricing.

No named `os-hub` file was found under the inspected local products cache and compiler mount; hashed managed publications were not excluded. Public fleet Cargo build accepts Wasm targets only. No supported remote native Hub artifact transfer or exact held-cut prewarm was established. No build was started.
