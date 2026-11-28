# PDF editor browser verification

The editor launched and accepted edits, but Save initially failed with `natural-file.archive-not-persisted`. Vite rejected the backbone worker request because package links inside the local dependency generation selected another checkout. The visible error came from the missing persistence worker, after the editor had accepted the title and text changes.

`repo dependencies sync --scope . --lang=en` reproduced the provider-link failure and stopped before changing any bindings. The local recovery used the existing, current-workspace `bindings.json` receipt and its member manifests to restore 134 matching redirects in the local dependency cache. Each replacement was atomic and confined to the local dependency generation. A fresh host on port 6261 loaded the worker from the current workspace and the editor downloaded new and incrementally saved PDFs again.

Fleet install link relocation previously descended into a symlinked install root or through a symlinked workspace slot, where it could rewrite links in an already mounted dependency generation. The fleet install route now checks that every component of each declared root is a physical directory on one device before visiting it. Restore checks the same boundary before extracting any dependency content. The regression vectors exercise both direct and intermediate aliases. Python independently checks the mounted checkout's links, and a signed-pack restore test checks that a rejected alias received no files. The initial suite ran on g1-m15 with 27 passing tests and both new relocation assertions failing. The revised suite ran on g1-m03 with 30 passing tests.

The browser used the PDF WASM staged November 27 (receipt hash `38976a2f5df3c029f27630d7cab6ff6abe70a4aba4df76c54daff558667e7dd2`). That component can still print store-replacement debug messages at error severity. The corresponding temporary output probes were removed from Rust in the store replacement initializer, the maintenance ladder and the staging ladder. A separate guest-close debug print was removed from the reactor call context. The nightly Rust parser accepted all four edited Rust sources. The browser still used the previously built WASM.

The normal serve target `repo run @semio-tech/framework-os-dev:dev-stdio-pdf-1-7-react-prototype --exclude-dependencies --lang=en` was also attempted. The local serve above used the existing ticket fallback after the repository graph service restarted its ownership scan about 16 minutes into planning. The default run was cancelled and released its leases. The alternate Semio-backed run also entered a cold graph scan after a capacity wait and was cancelled before serving. The existing fallback remains on `http://127.0.0.1:6261/`.

### Browser checks

The established Playwright journey runs in English and German, using the editor's actual actions, file chooser, downloads and keyboard controls. Saved artifacts are independently read with PyMuPDF and pypdf.

The complete run passed all 30 functional verdicts and 38 of 42 overall. Both locales passed new-document title and text editing, Save and Reopen, real two-page Open, incremental Save with the original bytes retained as an exact prefix, Export and Import, Details with a localized announced refusal, keyboard page move and page insertion, drawing and rotation.

PyMuPDF and pypdf read all 8 produced PDFs. Every classic xref entry pointed to its expected object. Each of the incremental saves had two xref sections. The page-operation PDFs contained the second A4 page, 90-degree rotation, the red rectangle, localized text and the edited title.

Two console verdicts counted the deliberately provoked `stdio.pdf.unknown-field` warning as a fault. The Details step now expects the exact logged command, window and diagnostic code, and separately asserts its localized alert. The remaining two console verdicts recorded a 15-second folder poll timeout, once on a document and once on the local catalog. Both flows eventually completed. In the shared native-host data directory, the OS archive journal is about 118 MB and is synchronously scanned for every catalog read. One direct local-catalog read returned HTTP 200 in 3.25 s. The browser retry retains the timeout as a failure.

The targeted retry ran English and German Details, German new-document Save and Reopen, and English accessibility. All 15 verdicts passed, including the four console checks that originally failed. Neither folder timeout recurred. The fallback kept the original shared data directory throughout the retry.

Fleet TypeScript source and tests passed `repo typecheck --no-importers` with zero errors.
