# Official Browser Stage — December 4

Official no-dependency serve target started with `SEMIO_VITE_HMR=0` and fresh ticket-local data. Source snapshot `ea8915ec2f97`; serve origin `http://127.0.0.1:61355/`; owner `a2ln572op5m`; instance `.cache/b/p/m/browser/prototype/instances/c9b88edf1e853ea9/stdio-pdf-1-7`. The target emitted a staged source identity warning; this is separate from the byte comparison below.

The following hashes were independently computed from the running instance and compared with `🗑️generated/transpile-export-command-gBLwbW/verified-components.json`.

| File | SHA-256 | Proof |
| --- | --- | --- |
| semio_hub_stdio_pdf_1_4_component.core.wasm | f9f42c5a5d6e5fb8261de79754f12427404721ac287a70ac1abd7f5cef191d34 | match |
| semio_hub_stdio_pdf_1_4_component.core2.wasm | bc2885368bcdb6e8a45f64824b1e78eb02408c59735b5d842b641660c3c81f24 | match |
| semio_hub_stdio_pdf_1_4_component.core3.wasm | c52c562d3a241e576b375bfe4f62e7e653e9144a92a235808c856e456dc5f5fd | match |
| semio_hub_stdio_pdf_1_4_component.js | 99713b315d985b1eed8cd3a033a29a395752bba029e25cffc8c184c9fbdb57ca | match |
| semio_hub_stdio_pdf_1_7_editors_component.core.wasm | 2a4dc9a7ec35687d94d807c71f5d44c1fd746ec7c0ee9456768b3d504d7d1522 | match |
| semio_hub_stdio_pdf_1_7_editors_component.core2.wasm | bc2885368bcdb6e8a45f64824b1e78eb02408c59735b5d842b641660c3c81f24 | match |
| semio_hub_stdio_pdf_1_7_editors_component.core3.wasm | c52c562d3a241e576b375bfe4f62e7e653e9144a92a235808c856e456dc5f5fd | match |
| semio_hub_stdio_pdf_1_7_editors_component.js | 398e97a24fab77a50a83d03bfb94613e9bbea42e63cb6ab1a273fa7bf0603300 | match |
| semio_hub_stdio_pdf_1_7_viewers_component.core.wasm | 8a01a2e6ff6e9e436b102fac7853a3f5d158f06040bcdc048bc936c7771f1b5e | match |
| semio_hub_stdio_pdf_1_7_viewers_component.core2.wasm | bc2885368bcdb6e8a45f64824b1e78eb02408c59735b5d842b641660c3c81f24 | match |
| semio_hub_stdio_pdf_1_7_viewers_component.core3.wasm | c52c562d3a241e576b375bfe4f62e7e653e9144a92a235808c856e456dc5f5fd | match |
| semio_hub_stdio_pdf_1_7_viewers_component.js | 90022b8d8c7ae6c896a21e5a9e62ce72ffa1ee9062400855abd6e779a7f81869 | match |
| 🌉️bridge.js | a31541f66dfd31cc587f876a88cca3eb2dd04f91b598886744cb623abe0b0633 | match |
| 🔣️.json | 00966f9bb39d3c967fad6b4186c69d8e4421cdba5718ff891529de2b7266f03f | match |
| 🛂️.descriptor.semio | 20651c5a8ee2b869aa597b09b6e07ec90951d913064a263fb717672a450e0aea | match |
| 🟨️.js | 9291e19a6e67207dcb5644de7d04182fc719c704e2967c554444070525da1b8b | match |

A targeted English and German `pdf-pane-journey.ts` ran against this origin with `PDF_OFFICIAL_COMPONENT_PROOF` and `PDF_OFFICIAL_INSTANCE`; it exited 1. Both locales passed the browser-received three-core hash proof and the localized range fault; text insertion and canvas painting also worked. Both new-document save attempts failed with `natural-file.invalid-request`, so the new-document save and console verdicts failed. The earlier `📓️official-save-path-refusal.md` identifies the same deterministic limit: the ticket-local `S_DATA_DIR` plus the natural-file reserved suffix exceeds 256 UTF-16 code units. The requested ticket-local directory was used here; the earlier short cache path alternative would be outside the ticket. Browser results are in `🗑️generated/official-bilingual-1204/journey.json`. No full matrix was run.

## Managed Runtime Retry

The first owned host was stopped normally. The replacement official no-dependency serve omitted `S_DATA_DIR` and selected `/Users/ueli/Documents/semio/.cache/b/p/m/persistent/development/m/data/s/c3e67d1018736bd7`, its authenticated development state. Its worst-case local-document path measures 223 UTF-16 code units and 223 UTF-8 bytes against the 256 limit. Source snapshot `79c20ff0c6ac`; origin `http://127.0.0.1:62263/`; instance `.cache/b/p/m/browser/prototype/instances/c9b88edf1e853ea9/stdio-pdf-1-7`; owner `a2ln572op5m`. The instance was reused and all 16 files above matched the proof both on disk and via HTTP 200. The served document reports stat-guard with HMR off, and the served async facade includes `sleepUnlessAborted`. The staged-source warning persists and does not establish source freshness.

The targeted `pdf-pane-journey.ts en de` run with the official proof and instance hooks passed 10/10 verdicts: both locales verified all three browser-received editor cores, inserted text, saved, reopened the title and text, announced the localized range fault, and recorded no unexpected console errors. `journey-oracle.py all` independently passed both saved PDFs with PyMuPDF 1.26.7 and strict pypdf: one page each, valid PDF 1.7 and exact xref offsets; English title `Edited in English` and text `Hello World`; German title `Geändert auf Deutsch` and text `Hello Welt`. The report and downloaded artifacts are in `🗑️generated/official-bilingual-managed-1204`. The full acceptance matrix and connected join were not run by this stage.

## Host Termination Investigation

After successful bilingual and oracle checks, port 62263 stopped listening. Execution session 17411 now returns Unknown process id, and the instance remains without its lease file. Launcher output was streamed to the execution session without a separate log; no terminal exit status, signal, or final serve log is available. The warden log records suspension and resumption of launcher PID 36367 under memory pressure, but no matching termination for launcher PID 36367, serve PID 60282, or instance PID 59885. The evidence does not establish whether agent completion ended execution, a supervisor cancelled it, or another cause applied. Browser and HTTP proof predates the stop.

For later full acceptance, run the documented official no-dependency serve target from the coordinating agent’s own long-lived supervised execution session, omitting S_DATA_DIR and setting SEMIO_VITE_HMR=0; direct both output streams to a ticket-generated log while retaining the session handle. Keep that owner active throughout acceptance, capture the printed origin and lease, verify current proof fingerprints and managed path, then run acceptance.ts e2e against it with the documented PDF_OFFICIAL variables and staged proof. Check owner and lease before and after the matrix and stop it through its own supervisor only after the run. This recipe uses the same governed foreground target, not a detached host service; persistence across agent completion is unverified. The detached repo graph service is not an official PDF serve owner. No host was restarted or browser launched during this investigation.
