# 💾️ PDF Persistence Verification

## Previously captured browser files

Strict pypdf 6.19.0 and PyMuPDF 1.26.7 opened 116 of 116 PDFs from the bilingual baseline and document, content, annotation, and view/history sweeps. The audit checked the final cross-reference pointer, page count and page rotation, and rendered every page. The separate baseline oracle also checked all classic cross-reference entry offsets. The English and German incremental Save files each had two cross-reference sections and contained their edited title and text.

Both incremental files kept the exact 963-byte source prefix and grew to 1,445 bytes in English and 1,468 bytes in German. The operation-specific oracle also confirmed both A4 page additions, 90-degree rotation, edited title, text, and red rectangle.

Run from the ticket with the existing browser outputs available.

```sh
G=🗑️generated
repo tools exec uv -- run --offline --with pymupdf==1.26.7 --with pypdf==6.19.0 python -I persistence-oracle.py "$G/r10-baseline" "$G"/sweep-*/ "$G/vh" "$G"/vh-*/
repo tools exec uv -- run --offline --with pymupdf==1.26.7 --with pypdf==6.19.0 python -I journey-oracle.py all "$G/r10-baseline"
```

The managed tool queue exhausted the available host memory allowance on this run. I used the installed `uv` as authorized fallback. Audit output was `🗑️generated/enc/corpus.log`.

## Protected files

The old lopdf test loaded without the password and then called `decrypt` on an object graph the library had left empty. The test oracle now gives lopdf the password when loading, checks that it authenticated, and verifies that a wrong password is refused. The first output from the old binary, RC4-40, independently passed strict pypdf and PyMuPDF. Both accepted the supplied user password, refused the wrong one, and read the two pages and the `Hello` marker.

The browser red run for protected Open used that native output through the real Open File picker. The existing served wasm returned the decoder's unclassified password refusal. The shell subsequently reported `natural-file.import-and-retirement-failed` and never opened the password dialog. The reproduction is `protected-open.ts`.

Both causes of the aggregate were the same refused actor return. The synchronous import passed a decode error into the native completion function, which refused the original return and stalled cleanup of the temporary instance. Synchronous decode errors now use the funded job-fault path already used by the controlled decoder. The shell can then distinguish the protected-file marker from genuine malformed/unsupported input.

The shell password unit suite produced 13 passes through `repo test-file`, including retry on a fresh instance, a wrong password, cancellation, a distinct retirement failure, and both supported languages.

The native `semio-s-artifact-stdio-pdf-mut-family-11 --lib` check compiled the protected decoder and its framework dependencies in the existing toolchain and build lane. The first encrypted Save run stopped before reaching PDF code because a shared reactor edit had an extra closing brace. The subsequent descriptor build reached and compiled PDF code, then failed on an unrelated `insert-image` cancellation-proof mismatch in the live app definition.

PDF-specific import now reads the shell's retry envelope. A protected graph authenticates against its cross-reference trailer before decrypting the retained COS objects. Stream filters receive decrypted bytes, including filters on object streams, while the original-file custody stores the encrypted PDF bytes with the retry envelope removed. Existing unencrypted files still use the clear graph path. The native profile fixture covers wrong and correct passwords, and the bounded paged import test compares page text with lopdf. A protected file can still exceed the copy grant when one ciphertext object is larger than a single funded decryption step.

The standard-security reader now validates the key length before selecting its cipher and requires complete AES-256 wrapped keys before authentication. The fixture adds malformed length cases alongside the normal password cases. The native inferences suite passed all 24 tests, including malformed lengths, pre-existing cases for plaintext metadata, all four supported algorithms, and user and owner passwords.

`protected-open-fixtures.py` also produces external AES-128 (2 pages) and AES-256 (16 pages, object streams) inputs. MuPDF and strict pypdf with its crypto extra authenticated and rendered both. This validates the browser fixtures before the PDF editor reads them.

Use a refreshed browser host and a protected native output created by the encrypted Save test. The browser driver retries after an incorrect password, edits the title, saves, and reopens the encrypted result to verify the title. The separate cancel case checks that the original window stays on the same document.

The acceptance runner uses both AES-256 and RC4 fixtures in English and German. Its protected-PDF row requires eight exact retry and cancel verdicts, and the independent oracle requires every downloaded result to retain encryption and the original text. The ordinary transfer sweep has separate cases for corrupt, non-PDF and archive input. The acceptance matrix contract passed 5 of 5 tests, its inventory passed, and `repo typecheck` passed for the three changed browser scripts. Strict pypdf and MuPDF both authenticated and rendered the two generated acceptance inputs before the browser run.

The fresh native PDF snapshot-value test binary passed both protected regressions. The synchronous route recognized a wrong credential and accepted the correct credential. The paged natural-file route opened the protected fixture under the browser grant and agreed with lopdf on the page text.

The current native Save regression passed RC4-40, RC4-128, AES-128, and AES-256. Semio accepted the user and owner credentials, lopdf agreed on the user-visible page text, and both refused an incorrect credential. Strict pypdf with its crypto extra and MuPDF independently authenticated all four newly exported files, preserved the expected text, and rendered both pages of each file.

```sh
PDF_JOURNEY_OUT=protected-open repo tools exec bun -- protected-open.ts
repo tools exec uv -- run --with pymupdf==1.26.7 --with 'pypdf[crypto]==6.19.0' python -I persistence-oracle.py --password u 🗑️generated/protected-open
```

## Authored page entries and page trees

The German Properties journey saved a page containing transition, transparency group, and custom `MyKey` values. The prior controlled browser importer deferred at `Page Trans` even though an independent reader could resolve those saved entries. The controlled lift now copies direct transition dictionaries, follows an indirect transition object, and preserves unknown page entries alongside the typed fields. The cold and controlled lifters share the reserved page-key list. The controlled path quotes the full owned backing before it clones and carries references in extra values into the retained graph. The existing page-owner close path receives the new retained values on cancellation.

Strict pypdf 6.19.0 independently generated and reopened both direct and indirect forms of the shared page fixture, including the transition duration and the nested custom string and decimal. The older Properties downloads held `/Di /90` as a name. The current Properties oracle expects a numeric `90`, so those older downloads only verify the presence and resolvability of the saved transition and custom entry.

The mounted native regression compares the full typed page with the cold lifter and checks the interactive allocation ledger. A second native regression checks both forms of import with a repaired empty page tree and with a dangling catalog page-tree reference. Rust parser checks passed. The targeted native test build and refreshed browser run were pending at the time of this entry.

The short protected-file envelope and retained-graph authentication helpers now live in their owning modules. The managed Cargo run first exceeded the import crate's 32-file source boundary and later exhausted its resource loan while preparing the Cargo owner. The warm native run is queued on the shared artifact lock. The browser build compiled the changed lift and import crates and reached the component crates.
