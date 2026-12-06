# Native OS MCP Stdio Ingress

The Unix `repo dev mcp stdio os` front door now reads the first available pipe bytes in Rust when the existing explicit OS backend override is eligible. The Rust session parser can prepare a bounded legacy initialize reply against the shared handshake schema. The prelude limit is 4,096 bytes. An anonymous Unix socket carries those bytes and the optional proposed response across the existing process replacement. The Original gateway prepends the exact input bytes once to the existing stdin reader. It checks the proposed response against its canonical reply after its own backend admission before it responds. The Rust prelude has no stdout writer.

The Original retains OS publication, backend launch, gateway refresh, cancellation and authorization. A discovered executable can still fail to start. An accepted initialize reply is the Original warming identity and subsequent tool discovery witnesses actual backend readiness. Malformed, modern discover-first and incomplete requests retain their byte stream and use the Original negotiation. Managed staging, explicit build-mode overrides, and Windows keep their existing launch path. The current native prelude production proof ran on macOS ARM64.

## Verification

- The independent Python decoder and Rust tests agree on all seven neutral fixture vectors. The maintained gateway tests passed 69 tests with 269 assertions, including the Original handling of proposed responses. The normal locked native CLI compile passed in 40.75 seconds. Its immutable SHA-256 is `c52cf38c49f9610791fc32b023aaa3cd472c66420542aed5ce310649d470b724`.
- The final public wire replay executed 15 scenarios on each binary against the same physical OS backend where appropriate. It matched JSON-RPC responses, IDs, refusal messages and exit status. It also checked a mixed initialize/ping/list batch with 28 real tools, byte-exact split UTF-8, unavailable or denied overrides, malformed executables, missing interpreters, a foreign ELF executable, immediate exit, replacement during the admission window, invalid mode or root, EOF, and SIGINT with a silent backend or blocked stdout. Blocked-stdout cancellation took 311 ms for the baseline and 295 ms for the candidate. A native-phase event and the native response's serialization order independently identified Rust's participation.
- The independent MCP SDK initialized in English and German and reconnected to the same actual backend. The wire comparison used frozen prior release `a9590b4b1f083cef4a06e17b4dd7a27ecd90121c09d5a67446535d913871fe5a` and frozen candidate `c52cf38c49f9…`. The final gateway code ran through the candidate's normal live Original. The registered successor, Source `1face312a068…`, contains all 14 exact files in the [material roster](native-os-mcp-warm-materials.txt).
- The locked physical source audit passed 384 first-party compiler units each on macOS ARM64 and Linux ARM64 musl, and 383 on Windows x64 MSVC. The Unix-only ingress package measures 4 files, 15,024 bytes and 92 active lines. The CLI library remains within its 18,500-line limit on macOS (18,416), Linux (18,295) and Windows (18,495). Reports are under `🗑️generated/os-mcp-warm-envelope`.
- The published macOS release `99d35bbbfd7d17d0bb3311c4e4fc24acbf800421a086da4b47e8a937167d2c98` passed the same 15 public cases against the prior release. An independent SHA-256 check tied the executable and all 14 physical live and sealed workflow inputs to that result. The SDK again found 28 tools in English and German. The full stdout pipe SIGINT case exited 130 in 299 ms, compared with 293 ms in the prior release. [Published subject](🗑️generated/routes/1face312a068-macos-os-mcp-subject.json) · [SDK replay](🗑️generated/routes/1face312a068-macos-os-mcp-sdk.log) · [Wire replay](🗑️generated/routes/1face312a068-macos-os-mcp-wire.log)
- The shared strict TypeScript check found two diagnostics in the sealed OS test fixture. It needed to apply the existing neutral step type before locating staging and check that the SDK parsed a request ID before binding it to SQLite. The post-seal fixture correction leaves the published implementation bytes unchanged. The full gateway suite still passed 69 tests and 269 assertions after repair. [Shared TypeScript log](🗑️generated/routes/os-mcp-warm-prelude-tsc-3584.log) · [Post-seal test digest](🗑️generated/routes/native-os-mcp-warm-tests-postseal.json)

## Performance

Seven interleaved starts used the same frozen candidate and actual OS backend. For the retained trial, an explicit `SEMIO_BUILD_MODE=prototype` supplied the same effective build mode while keeping Original ingress. Resource use was sampled once the real tool list arrived.

| Median | Retained | Native prelude |
|---|---:|---:|
| Initialize reply | 516.1 ms | 546.4 ms |
| Actual tool list | 652.2 ms | 656.3 ms |
| Resident memory at tool list | 214,464 KiB | 212,896 KiB |

Initialize times ranged from 419 to 670 ms and from 526 to 1,664 ms respectively. This sample establishes no latency or memory improvement. Backend warm admission and the session runtime remain in the measured critical path. The [resident grant audit](resident-os-mcp-grant-audit.md) records the remaining supervisor work.

The repeatable fixtures are [the independent protocol oracle](verify-os-mcp-warm-prelude.py), [the public wire comparison](verify-os-mcp-warm-wire.py), and [the public SDK comparison](verify-os-mcp-warm-sdk.mjs). Generated receipts are in `🗑️generated/routes/os-mcp-warm-wire-final.log` and `🗑️generated/routes/os-mcp-warm-ready-benchmark.log`.
