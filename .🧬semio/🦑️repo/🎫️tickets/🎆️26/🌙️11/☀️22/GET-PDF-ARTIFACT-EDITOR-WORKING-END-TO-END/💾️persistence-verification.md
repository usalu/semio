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

The fresh native PDF snapshot-value test binary passed both protected regressions. The synchronous route recognized a wrong credential and accepted the correct credential. The paged natural-file route opened the protected fixture under the browser grant and agreed with lopdf on the page text. The same binary passed two unencrypted controls for bounded Open and rotation with retained objects.

The first refreshed browser component returned `natural-file.secret-rejected` through the real AES-256 file picker. The terminal media adapter had already received the app's refusal and retired its operation, then raised that refusal as a native actor failure. The command cleanup then raised a second authority failure and the shell correctly withheld the prompt while retirement failed. The adapter now keeps the bounded refusal attached to the completed media command and publishes it through the ordinary command-fault frame after input retirement. Native actor refusal remains reserved for failures of the actor turn. The rebuilt 1.7 guest was isolated and its three Wasm cores, JavaScript factory, and worker matched their served HTTP bytes. It passed all eight chooser journeys across English and German using AES-256 and RC4. In each retry, the actual dialog rejected a wrong password, accepted the correct password, and reopened the encrypted Save after a title change. Each cancellation retained the previously open title and pages. Strict pypdf and MuPDF read and rendered all four downloads, agreed on the edited titles and page text, and refused the wrong password.

The current native Save regression passed RC4-40, RC4-128, AES-128, and AES-256. Semio accepted the user and owner credentials, lopdf agreed on the user-visible page text, and both refused an incorrect credential. Strict pypdf with its crypto extra and MuPDF independently authenticated all four newly exported files, preserved the expected text, rendered both pages of each file, and refused an incorrect credential for each file.

All four targeted native encrypted Save tests passed. The suite covered fresh ciphertext across browser and reference grant sizes, cancellation, bounded refusal when a single unit exceeds the copy grant, encrypted reopen after changing the title, and removing encryption. The pypdf and MuPDF audit also opened and rendered the resulting clear file with no password and confirmed its text.

Run the bilingual acceptance from the repository root with `ticket` set to this ticket directory.

```sh
PDF_JOURNEY_OUT=protected-open PDF_JOURNEY_FIXTURES="$ticket/🗑️generated/fixtures" repo tools exec bun -- "$ticket/protected-open.ts"
repo tools exec uv -- run --with pymupdf==1.26.7 --with 'pypdf[crypto]==6.19.0' python -I "$ticket/persistence-oracle.py" --password user --require-encryption --required-text "Plain Page" "$ticket/🗑️generated/protected-open"
```

## Authored encryption in the browser

The isolated HTTP-verified 1.7 guest passed all 28 verdicts for the actual Set Encryption form in English and German. It saved RC4-40, RC4-128, AES-128, and AES-256, and saved a readable clear document after each Undo. For explicit removal the sweep saved a new AES-128 document, cleared the algorithm through the form, and saved the document again. The acceptance matrix requires both removal checks. Its six managed suite assertions passed.

Strict pypdf and MuPDF independently verified all twenty downloads. The readers agreed on the three pages and their text, rendered every page, accepted the fixture user and owner passwords on protected files, and refused the wrong password. The encrypted files held the corresponding `/V` and `/R` fields, and the Undo and removal files opened directly without an `/Encrypt` trailer entry.

The follow-up sweep also verified all eight Redo saves and both RC4 variants reopened through the actual password prompt in each locale. The two AES variants authenticated and then stopped at the controlled `Catalog EmbeddedFiles` boundary. Strict pypdf and MuPDF confirmed that the original and all four authored encrypted downloads retain the same `attached.txt` and its 18 bytes. The controlled lifter now walks listed attachments under its existing resumable name-tree cursor, admits the file specification and stream backing before copying it, and transfers the native attachment role into the typed snapshot. A focused paged natural-file test authors and reopens the attachment under AES-128 and AES-256 and compares the retained bytes with lopdf.

## Authored page entries and page trees

The German Properties journey saved a page containing transition, transparency group, and custom `MyKey` values. The prior controlled browser importer deferred at `Page Trans` even though an independent reader could resolve those saved entries. The controlled lift now copies direct transition dictionaries, follows an indirect transition object, and preserves unknown page entries alongside the typed fields. The cold and controlled lifters share the reserved page-key list. The controlled path quotes the full owned backing before it clones and carries references in extra values into the retained graph. The existing page-owner close path receives the new retained values on cancellation.

Strict pypdf 6.19.0 independently generated and reopened both direct and indirect forms of the shared page fixture, including the transition duration and the nested custom string and decimal. The older Properties downloads held `/Di /90` as a name. The current Properties oracle expects a numeric `90`, so those older downloads only verify the presence and resolvability of the saved transition and custom entry.

The native testkit passed the complete typed comparison with the cold lifter for both transition forms and stayed inside the interactive allocation ledger. A second test passed in the same binary for repaired empty trees and dangling catalog page-tree references. The independent cold-import regression also refused a dangling page tree. The existing real-world controlled-lift fixture ledger passed in the same testkit.

The fresh German Properties journey passed the independent Save, reopen, Undo and Redo assertions. Strict pypdf read a Fly transition with numeric direction 90, page duration 3, a DeviceRGB transparency group, and `/MyKey /Hello`. Undo removed the authored entries and Redo restored them. A fresh Open of the saved file allowed changing the direction to 270 and duration to 5 and saving those values. A second Undo and Save restored 90 and 3 while preserving the group and custom entry. The sweep's two console-cleanliness rows failed because the Snapshot Details surface exceeded its 128-node limit with 129 nodes.

The short protected-file envelope and retained-graph authentication helpers now live in their owning modules. The final managed run completed source admission for the import crate and reached Cargo's compiler step, clearing the earlier 32-file boundary. The warm native registration lane compiled the targeted tests. The browser build compiled the changed lift and import crates and reached the component crates.

## Changed files

The PDF paths below are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base`.

- `✏️editor/🦀️.rs`
- `✏️editor/🧪️tests/🔬️unit/🦀️.rs`
- `✏️editor/💾️native-save/🧪️tests/🔬️original-save/🦀️.rs`
- `🔮️oracles/🦀️.rs`
- `🚪️io/📥️import/🦀️.rs`
- `🚪️io/📥️import/🔁️controlled/🦀️.rs`
- `🔨️modules/🔗️xref/📥️retained-graph/🦀️.rs`
- `🔨️modules/🔗️xref/📦️normal-projection/🦀️.rs`
- `🔨️modules/🔐️encryption/🦀️.rs`
- `🔨️modules/🔐️encryption/🧪️tests/🔬️unit/🦀️.rs`
- `🔨️modules/⬇️lift/🦀️.rs`
- `🔨️modules/⬇️lift/🧱️lifter/📦️packages/🦀️rust/🦀️.rs`
- `🔨️modules/⬇️lift/🧩️lifter-and-document/🦀️.rs`
- `🔨️modules/⬇️lift/🧭️navigation-and-annotations/🦀️.rs`
- `🔨️modules/⬇️lift/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🦀️.rs`
- `🔨️modules/⬇️lift/🧩️lifter-and-document/🧭️document-lift/🧭️controlled/🧪️tests/🔬️unit/🦀️.rs`
- `🧪️tests/🧫️fixtures/📃️page-authored-entries/🔣️.json` (added)
- `🧪️tests/🧫️fixtures/🔒️natural-file-profile-encryption/🔣️.json` (added)
- `🚪️io/📥️import/🔑️protected-open/🦀️.rs` (removed after folding into the import module)
- `🔨️modules/🔗️xref/📥️retained-graph/🔑️security.rs` (removed after folding into the retained graph module)

The framework natural-file job publishes synchronous decode failures through the job-fault lane in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs`.

The framework terminal media-command changes are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`.

- `🧵️instance/🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs`
- `⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🦀️.rs`
- `⚛️reactor/🏃️runtime/🔄️exchange/🔀️plugin-exchange/🦀️.rs`

The binary mutation dependency now applies its existing recursion limit at the actual crate root. The two paths, relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/💾️binary/🏅️standards/🔖️raw/🪆️subsets/✳️any/🧬️schema/🧬️mutations`, are `🦀️.rs` and `📦️packages/🦀️rust/🦀️.rs`.

The ticket scripts and reports changed were `acceptance.ts`, `acceptance-features.json`, `acceptance-coverage.test.mjs`, `sweep-document.ts`, `protected-open.ts`, `protected-open-fixtures.py`, `persistence-oracle.py`, and `💾️persistence-verification.md`.

The re-carve planner now reads the Rust recursion limit from each existing generated crate root and carries it forward when that crate is regenerated. If crates are merged, the resulting root keeps the highest applicable limit. The managed re-carve suite passed nine tests on `g1-m03` with Tree-sitter validating the generated Rust and a byte-for-byte delta check proving that the unchanged owner needs no rewrite. Managed typechecking passed all five planner and test files. The live binary layout reader detected the `256` limit on the binary mutation and raw component roots. A full read-only binary dry plan stopped at the existing `io-registry-unit` include during source-closure measurement, before it rendered the root.

The re-carve planner changes are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library`.

- `🏗️authoring/📦️crate-tree/📝️render/🟦️.ts`
- `🏗️authoring/📦️crate-tree/🧱️carved-layout/🟦️.ts`
- `🏗️authoring/📦️crate-tree/🗺️plan/🧮️pack/🟦️.ts`
- `🏗️authoring/📦️crate-tree/🗺️plan/🧮️pack/🏗️crate-drafts/🟦️.ts`
- `🧪️tests/📦️crate-tree/♻️recarve/🟦️.ts`

## Stdio PDF shard preparation

The first warm native build compiled the restored PDF bundle and all three shards. It emitted a descriptor that differed from the committed pair at the `objects` interactions of ten apps. The subsequent managed composition preparation rewrote each shard root and removed its manually restored Rust recursion limit. The next native build refused the depth-130 query at the PDF 1.4 and 1.7 editor roots. The composition generator now places Rust's recommended limit of 256 into every runtime shard root. The managed production-preparation suite passed all four tests, including regenerating the shard roots in two scratch compositions and reading back each emitted limit.

These paths are relative to `🌎️hub/🧩️compositions/🗄️stdio`.

- `🧩️composition/🟦️.ts`
- `🧩️composition/🧪️tests/🧱️production-preparation/🟦️.ts`
- `🧩️extensions/📘️pdf/🧩️shards/4️⃣1.4/🦀️.rs`
- `🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/✏️editors/🦀️.rs`
- `🧩️extensions/📘️pdf/🧩️shards/7️⃣1.7/👁️viewers/🦀️.rs`

The rebuilt native descriptor emitted three component entries and twenty app entries. Its two unique hosted schemas are `stdio.pdf` and `stdio.pdf.1.7` for `s.stdio.pdf`. The independent Python descriptor check agreed with the production trusted-catalog selector, which admitted `stdio`, `stdio-pdf`, and `space` using the verified JSON and Pack pair. The pre-settlement exact native test reported the expected diff against the tracked pair. The earlier shared stage refused its 1.4 component because the older module lacked the Objects interaction in the newly emitted descriptor.

A later shared retirement trace used a Unix-only file-descriptor helper. The two trace calls in `🧰️framework/🔨️modules/🌱️value/♻️retirement/🎮️controlled/🦀️.rs` now carry the same Unix gate, so the supported WebAssembly and Windows targets compile the diagnostic-free path and Unix retains its trace. The complete three-component rebuild includes the subsequent worker, Pack clock, and history changes. Earlier isolated password proof identifies the standalone editor candidate and its independently HTTP-verified artifacts.

The current native mounted regression initially stopped in the shared declared-verb test harness before running the PDF test. `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️testing/🧪️artifact-app-instance-laws/🔎️declared-verb-probing/🦀️.rs` now constructs the same command iterator independently for boot selection and the sequential command probes. Both uses retain the declared command order and compile without requiring the opaque mode iterator to implement `Clone`.

The PDF 1.4 canvas crate's local `page` import supplies the shared 1.7 canvas. The revision-guarded replacement command belongs to the separate 1.4 page form. Its registration now lives in the 1.4 editor-kit builder immediately after the canvas commands so each 1.4 editor declares it once. The existing app-definition test checks this through the assembled command roster. The changed paths are relative to `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards`.

- `4️⃣1.4/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️canvas/🦀️.rs`
- `4️⃣1.4/🪆️subsets/🧱️base/✏️editor/🎭️modes/✏️edit/🪟️windows/🪟️main/🧪️tests/🔬️unit/🦀️.rs`
- `7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🧰️kit/🧾️pdf14/🦀️.rs`

The newly emitted native descriptor includes the Artifact Tree body for all ten PDF editor apps and preserves three component entries, twenty app entries, and exactly two hosted PDF schemas. The production descriptor settler wrote 1,844,794 JSON bytes and 925,266 Pack bytes into `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🔣️.json` and `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/🛂️.descriptor.semio`. Both tracked files matched the native pairs byte for byte. The Pack SHA-256 is `611ef8b7d3f8709f4a4f37bfd84acc5d4f9ebe50a00c558a5fb87d554ab59071`.

The exact native committed-descriptor test passed after relinking its unchanged test source against the artifacts identified by the emitted test's Cargo fingerprints. The link used the corresponding Rust metadata and libraries. The test's newly emitted JSON and Pack also matched both tracked files byte for byte.

The focused native bounded-lift regression passed for AES-128 and AES-256 under the interactive browser allocation ledger. Both retained attachment records agreed with the authored fixture, the stream roles matched the reference lifter, and lopdf independently decrypted the attachment payloads to the same bytes. The current mounted natural-source regression and fresh browser runs are tracked separately from that unit-level proof.

## PDF app dispatch crate boundaries

The host capacity warden recorded approximately 1.6 GiB of resident memory for each of the original three app assembly rustc processes and terminated them at the existing 1,536 MiB per-process limit. The PDF 1.4 dispatch now closes three viewer apps and three editor apps in two independent libraries. Each 1.7 shard closes base, A, E and H in one library, and UA, VT and X in a second. Each of the three public shard packages delegates through two closed enums, with concrete `From` routes retained for the existing registration builder. The generated component entry points, names and registration order remain in their original owners. The six new libraries link as ordinary Rust libraries and add no runtime dependency outside the repository.

The managed production-preparation test passed four tests and 214 assertions. It exercised the actual schema authority, scratch preparation with examples present and absent, the exact library coverage of each shard as independently enumerated with SQLite, every generated dependency path, all concrete conversion routes, and the one-to-one mapping from public shard crate to deployable cdylib. A separate native build compares its emitted JSON and Pack to the paired artifact above. The WASM build is running under the existing warden.

Changed paths are relative to the repository root.

- `🌎️hub/Cargo.toml` and `🌎️hub/Cargo.lock`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🧬️schema/🔣️.json`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🔣️.json`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts`
- `🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🧪️tests/🧱️production-preparation/🟦️.ts`

Each shard or group directory listed below contains the changed `🦀️.rs` and `📦️packages/🦀️rust/Cargo.toml`. Paths are relative to `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️shards`.

- `4️⃣1.4`
- `4️⃣1.4/✏️editors`
- `4️⃣1.4/👁️viewers`
- `7️⃣1.7/✏️editors`
- `7️⃣1.7/✏️editors/🗂️base-a-e-h`
- `7️⃣1.7/✏️editors/🗂️ua-vt-x`
- `7️⃣1.7/👁️viewers`
- `7️⃣1.7/👁️viewers/🗂️base-a-e-h`
- `7️⃣1.7/👁️viewers/🗂️ua-vt-x`

Both the generator and its preparation test pass managed TypeScript checking. The longest new relative source path occupies 169 UTF-8 bytes.

## Authored encryption oracle

`persistence-oracle.py --authored-encryption` checks the exact security-handler revision, wrong-password refusal, owner authentication, all three page markers and rasters, and the `attached.txt` body in strict pypdf and MuPDF. The earlier redo run supplies 26 independently validated downloads, including both locales and the four algorithms. Application Reopen remains a separate observable checked through the browser chooser. The managed `uv` tool waited for host capacity, so this small audit used the permitted installed `uv` fallback.

```sh
repo tools exec uv -- run --offline --with pymupdf==1.26.7 --with 'pypdf[crypto]==6.19.0' python -I persistence-oracle.py --authored-encryption 🗑️generated/authored-encryption-redo
```
