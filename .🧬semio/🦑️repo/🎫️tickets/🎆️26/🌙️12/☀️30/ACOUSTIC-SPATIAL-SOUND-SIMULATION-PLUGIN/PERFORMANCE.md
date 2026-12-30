# Acoustic performance check

The registered Bun runtime exercised the production browser engine on this host. One warm-up preceded five measured runs for each case. The results describe local compute and do not measure display, worker queues, or audio rendering.

- A 32 × 32 coverage grid for the shared room fixture took 23.2–34.4 ms. The slowest row took 2.1 ms.
- A room at the supported maximum of eight sources and eight listeners produced all 64 pairs in 12.2–12.9 ms. Every listener had its own heading.

A single order-40 specular analysis evaluated 88,641 candidate images in 8.1–13.8 ms across five warm JavaScript engine runs on this host. A separate optimized Rust run averaged 1.12 ms across 20 iterations. These timings exclude browser worker start, delivery and display. Browser work is processed in turns of up to 4,096 candidates with progress and worker cancellation.
