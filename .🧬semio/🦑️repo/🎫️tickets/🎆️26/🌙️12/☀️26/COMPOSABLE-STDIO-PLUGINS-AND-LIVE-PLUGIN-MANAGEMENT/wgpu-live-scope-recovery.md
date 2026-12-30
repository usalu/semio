# WGPU live scope recovery

The live WGPU listener installs the issued scope handler before it reads the first roster. Each request still verifies the issued control and receives the latest authenticated roster under the original concurrency and time bounds. An unavailable roster returns 503 and the next request can recover on the same server. Prepared source cuts still verify their captured roster before serving.

When readiness times out for an explicitly configured Hub, the server can keep scope and discovery available at that exact origin under the live serve owner. Local-only mode, prepared cuts and implicit providers retain their existing admission. Hub origins are validated before use. The module relay remains fenced during the outage. Browser boot now also rejects a marked frontend page at a foreign HTTP origin.

| Check | Repository receipt |
| --- | --- |
| Red, eager live roster construction during a temporary outage | `20261227T145047222Z-36488-5llk17` |
| Red, explicit live Hub fallback cases | `20261227T145217842Z-47690-yd1kx2` |
| Red, foreign page accepted the issued scope marker | `20261227T145539793Z-72040-eg1og4` |
| Live reader retries after failing the first read, with three revisions and SQLite membership checks | `20261227T145453239Z-66402-i2kg5w` |
| Eight explicit, isolated and retained-cut origin cases | `20261227T145452998Z-66405-0ib6gc` |
| Real TCP middleware, browser reader, discovery and scoped proxy after the last source change | `20261227T145556638Z-74153-jvzt0k` |
| Actual forwarded loopback adapter and browser-origin rejection | `20261227T145556055Z-74152-zinmpx`, `20261227T145556020Z-74151-fym80b` |
| Retained cut and forged-control rejection | `20261227T145453072Z-66407-v99whg` |
| Browser entry closure | `20261227T145605504Z-75174-gzqfjr` |

The isolated startup proof exercises the actual origin selection function and the server call sites. The live reader proof exercises the actual reader body with injected control and roster ports. The real TCP proof exercised a fixture Hub. Separate real host discovery checks verified that scope and catalogue failures are retryable. Full mounted browser startup and production component execution remain pending.

The exact thirteen-owner descriptor publisher was alive before admission at `20261227T145517418Z-69230-c2waez`. Its release follower was alive on the same sample. No source-current compiled Wasm fixture implements the required production guest world. See [discovery recovery](wgpu-post-start-discovery-recovery.md), [component fixture inventory](wgpu-component-fixture-inventory.md) and [native and Wasm verification review](native-wasm-verification-lane-review.md).
