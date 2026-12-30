# Installed release cold payload

The canonical Chromium cold-boot journey against the accepted package recorded 57 requests and 34,346,762 response bytes. Its gzip estimate was 26,238,939 bytes. The local package server did not establish the public CDN’s content encoding or mobile-network timings. Physical post-install startup was 1.26 seconds cold and 0.86 seconds warm, measured on loopback.

The corresponding server log includes the 8,093,206-byte renderer chunk and all three precompressed core parts, totaling 22,913,285 bytes. The entry invokes the renderer chunk during boot. The installed 26,529,537-byte Wasm resource appears inside a separately initialized module and has no GET in the cold log. Counting that file as startup payload would overstate the transfer. No independently deferrable large request was identified in the observed startup.

The installed optimized component contains a 89,949,999-byte code section and a 7,808,551-byte data section. It has no WebAssembly custom sections to strip. A second source-level stripping pass therefore has no obvious metadata savings. The code and data sizes were parsed from the optimized 98,592,277-byte Wasm binary (20261229T152918760Z-65115-6dvu7i). Request evidence comes from the staged browser acceptance (20261229T145208133Z-61908-qmt5pn) and the separate installed browser journeys (20261229T145938613Z-80380-fxgeik).

A separate managed Chromium smoke is checking cold startup progress and readiness over a deliberately throttled loopback connection. This will bound the local startup claim without introducing an unproven change to the installed release.


## Verified corrected startup and cancellation

The corrected staged release passed the 20 Mbps / 50 ms Chromium smoke in acceptance run 20261229T155014298Z-20991-ipcpc9. Controls became usable at 16,452 ms and the 256 × 256 preview decoded at 16,595 ms. Five successive samples observed the detailed program download at partial progress and zero observed the stale 100% timing. Both browser exceptions and attempted off-origin requests were zero. These timings describe the intentionally throttled local test.

The same acceptance run exercised cancellation during the actual partial download. The user-facing cancellation state appeared 50 ms after pressing Cancel, and offered Try again. Clicking that control restored a decoded 256 × 256 preview 16,307 ms after retry. The loopback server saw broken pipes from closed download connections, consistent with cancellation. Chromium logged zero page errors and attempted zero off-origin requests. This test proves explicit cancellation and app retry for the local staged package.


The strict throttled startup test also passed against the physical Pages checkout after promotion (20261229T161036577Z-80824-06omip). Controls were available after 16,407 ms and the decoded 256 × 256 preview appeared after 16,490 ms. Five positive, incomplete program-download samples showed the detailed notice. Zero showed the stale generic 100% label. No page errors or off-origin requests were observed.

## Cold transfer release gate

The throttled cold Chromium case now has a 40 MiB cap on response bodies selected by the receipt-pinned loopback server. This includes requests issued by Wasm workers and repeated GETs. HEAD carries only headers. The server counts the body lengths it commits to serve, including a body if a browser disconnects during it. The limit covers the local package delivery path. Public CDN encoding and browser timings are measured separately.

Two earlier acceptance logs reconstructed against the current physical Pages receipt each show a first navigation of 42 GETs and 35,210,482 matched bytes, leaving 6,732,558 bytes of margin. The regression exercises real loopback HEAD and GET requests at and above the configured limit. All four acceptance-server tests passed. The candidate must still pass the live throttled cold gate.

The 42 historical first-navigation GETs from the physical acceptance log were replayed over loopback through the new receipt-pinned server against the current physical checkout. The gate counted exactly 35,210,482 response-body bytes and passed with the 41,943,040-byte limit. This replay verifies the inputs and the body accounting, while Chromium timing for the changed package remains pending.
