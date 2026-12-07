# Published macOS release 27bcdbdecd9f

Registered source 27bcdbdecd9f produced frozen optimized executable 58408191efb48a1dfe985f34ce549f2f4376c00e55cf2e6a333752cd2b661253. The matched release receipt hashes to 9b8b54f995bec28a64fae10fba3467bd640eccaa51c6a0bc9b878b4b41de7039. Native test-file selection matched the complete reference for sealed English and live English and German, including the expected native execution marker.

| Measurement on this Mac | Previous optimized release | New optimized release |
| --- | ---: | ---: |
| Broad search | 929 ms | 355 ms |
| Broad query with a misspelling | 565 ms | 357 ms |
| Scoped definitions | 27.3 ms | 30.9 ms |
| Resident Inputs projection, 617,137 input bytes | 69.36 ms | 68.99 ms |
| Help in a fresh process | 10.40 ms | 11.20 ms |
| Version in a fresh process | 11.07 ms | 11.41 ms |
| MCP dry run in a fresh process | 16.22 ms | 15.08 ms |

The search measurements are medians over five alternating pairs with byte equality in all three cases. The Inputs measurement used eight samples per binary on identical inputs and matched optimized profiles. Startup used seven fresh processes per command per executable with other jobs running. The installed launcher took 18.81 ms for help, 19.59 ms for version, and 22.11 ms for the MCP dry run in that run. Differences reflect complete releases and load. [Search](🗑️generated/routes/search-broad-parent-prefix-public.json) · [Release profiles and samples](🗑️generated/routes/27bcdbdecd9f-resident-release-measurement.json) · [Startup subjects and samples](🗑️generated/routes/27bc-gate-startup.json) · [Public test routing](🗑️generated/routes/27bcdbdecd9f-suite-overlap-public.log).

The bilingual public Inputs test itself passed 46 assertions. The surrounding fixture exceeded its graceful shutdown allowance for a private Graph host. The harness now rechecks the registered process start time and escalates termination on confirmed fixture-owned survivors. A repeat with complete cleanup is in progress. The full migration and native Linux and Windows acceptance remain open.

## Interactive verification and release conditions

On macOS the standalone TUI linked from the published dashboard library passed five bilingual fleet/load repetitions, five preferences-startup repetitions and six action journeys. Fixture task launches took 134–135 ms and stops took 105–114 ms. Live private fleet detail took 42–47 ms. Ordinary store recovery took 873–913 ms, and a torn publication took about two seconds to recover. One first English frame took 613 ms versus 9–26 ms on warm launches. Actual Windows and remote-worker journeys require separate acceptance.

The 27bc artifact passed 11 planner checks and 17 of 18 interface checks. Guarded Bun under the later live tool registry was the outstanding interface. The newer matching focused executable passed Guarded Bun and actual installed Tectonic in both languages. Registered successor 1666eabd201d sealed the updated Rust command parser, usage projection, Cargo cancellation changes and compact import discovery.

The first Inputs repeat retired its fixture host cleanly but exceeded available disk capacity for the 3 GiB graph image. An obsolete ticket-owned 27.9 GiB execution image was withdrawn after seven mount identities matched, source checksums matched, open-file checks passed, and every mount detached without force. Physical host free space rose from 1.76 GiB to 29.20 GiB during retirement. Inputs and public Cargo execution have restarted under ordinary capacity admission. [Retirement](🗑️generated/routes/execution-proof-retirement.json).

After disk reclamation the frozen 27bc release passed all 46 public bilingual Inputs assertions again, and its exact fixture host exited on graceful termination. The complete registered proof returned status zero. In the PTY tail investigation, the slow first launch spent 581 ms between process spawn and the first output byte. Once alternate-screen output arrived, the visible label followed within 1–4 ms. [Inputs proof](🗑️generated/routes/27bc-inputs-headroom.log) · [Host retirement](🗑️generated/physical-graph-27bcdbdecd9f-headroom-retirement.log).
