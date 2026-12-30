# Flow browser engine gzip diagnostic

The channel-27 Pages trial `026c595a57b0cf6a` lists `assets/flow_core_bg-BW06qc74.wasm` at 35,873,461 bytes. This is the browser engine Wasm. Component core delivery is a separate path that already supports gzip.

The diagnostic streamed the existing engine through compression and decompression and checked decoded SHA-256 against the same source stream. Gzip level 6 produced 7,026,095 bytes, saving 28,847,366 bytes. Level 9 produced 6,997,925 bytes, saving a further 28,170 bytes. The local compression-plus-verification measurements were 391 ms and 560 ms respectively. Both decoded to 35,873,461 bytes with SHA-256 `d428542436737802db6c8d5a96f0ea5c87667c7477ebc73a607ba46c5dc158ff`. The bound script is `flow-engine-gzip-diagnostic.mjs`, receipt `20261228T152944199Z-65198-wul3uk`.

The diagnostic produced no file and changed neither Pages nor a product. These are local packed sizes and pipeline measurements, with no deployed HTTP encoding, browser compile time, or startup performance claim. Any authored transport change needs matching loader and Vite path custody, correct decoded sizes for the listing/cache/range contract, and real cold and offline native browser acceptance on the exact artifact.
