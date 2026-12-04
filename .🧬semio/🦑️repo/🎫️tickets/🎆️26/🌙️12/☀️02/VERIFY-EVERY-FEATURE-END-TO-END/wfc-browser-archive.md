# Hosted WFC archive verification

The archive replay uses the same verified WFC component and staged activation as the successful solve coverage. Before launching Chromium, the owning runner verifies the raw component, activation inventory, and each served core. It verifies the served cores again after the scenario.

The [browser replay](wfc-browser-archive.mjs) starts with the authored corridor, uses the editor's visible Pin Slot form to pin room-a to room, and checks the rendered pin before exporting. The browser downloads through Export Document. A new browser context opens the same unedited example and uses the physical Import Document file picker to open the archive. The test requires the restored rendered pin to match the edited state. For 3D it measures the scene instance identity. For 2D it requires at least 1,024 pixels in the authored room tile RGB in the rendered preview after a baseline with zero.

The production archive reader and writer validate the export framing in the browser test. The [independent Python and SQLite reference](verify-wfc-browser-archive.py) checks the version, exact parent Pack and SPR bounds, archive hash, and equivalent restored state. It runs after the browser gives it a new archive and completed evidence.

Both replay origins have started and their Playwright children are running. The pin, download, and fresh-context import results remain open.

## Descriptor ownership failure

The first interaction found the physical Pin Slot form in each editor. The test originally assumed a hyphenated row ID. The actual controls use the shell's `pinSlot` element namespace. With the corrected selectors, both runs reached the executed input and the guest refused it with `window kind wfc-graph does not own action pin-slot`. Neither first retry exported an archive.

The staged semantic descriptor lists Pin Slot under the Graph window's actions. The fresh WFC component is compiled from source that registers Pin Slot as an artifact-level command. The shell's dispatch rule gives an authored window action precedence, so the mismatched descriptor necessarily routes the menu click through the wrong channel. The window ownership check correctly refused it. The preview had staged the checked-in descriptor with a newer executable component.

The native descriptor emitter ran against the exact raw component used by both successful solve replays. The emitter binary and component were pinned by SHA-256. The restager admitted the emitted canonical Pack and JSON after both WFC editors declared Pin Slot at app scope. It retained the same browser Wasm core bytes and issued new isolated activation receipts. [Emitter input](describe-exact-component.mjs) [Verified restaging](wfc-restage-exact-descriptor.mjs)

The emitter exited successfully. The canonical descriptor digest is `afcc4f155f83cbf8d7e4a8efb3f322b1450ec383141f045f9c33824085ae00e5`. Both isolated stages verified activation `e6046d7f3c10271f2177aea5d4f2e9b8f4e9fdfe91222ee9e620b6e69a5178d5` and primary browser core `f44cc4c05ba5f713b5dd51360ba7cc0b2b398faa64a8dcd43de1295bc826f055`. The two replay origins confirmed that the corrected Graph action menu no longer advertises Pin Slot. The next replay selects the app command from the shell command palette.

The corrected app command was physically executed through the command palette. Chromium's 3D scene displayed the exact instance `room-a · room`. The input funnel owns archive transfer under the artifact command IDs `exportArtifactDocument` and `importArtifactDocument`. Both are present in the same exact descriptor. The follow-up replay invokes those two entries through the visible palette and waits for Chromium's actual download and file picker.

Both replay origins applied the pin visibly and downloaded the archive. The 2D file is 953 bytes with SHA-256 `951b0ea392b8b57ef94e977fe65cc55dae3426ade667003abd544373cbc710e3`. The 3D file is 958 bytes with SHA-256 `c747fc5da8eb1f57c10b797828b3ce1bf39d36337cd61b3e0fb56043a0604505`. The browser's production decoder read and re-encoded both downloads before opening the fresh contexts.

The 3D archive was physically selected in the new browser, whose clean preview had no scene instances. It restored exactly one reported scene instance, `room-a · room`, with no console or page errors. The runner reverified all served core bytes after the interaction and exited zero. The independent Python and SQLite check passed on the actual 958-byte download and restored scene. [Archive verification](verify-wfc-browser-archive.py)

The first 2D replay reached the physical file picker in the fresh context. Playwright's element screenshot waited for stable layout after import and hit its eight-second timeout. There was no page or console error, and restored pixels remain unverified. The next 2D run captures the actual preview bounds directly from the viewport and retries a transient screenshot timeout within the existing observation deadline.

The corrected 2D capture passed. The original and fresh-context previews both started with no authored room color. The physical pin and subsequent import each rendered `[96, 165, 250, 255]` over the required area with no page or console errors. The fresh browser selected the actual 954-byte download with SHA-256 `9897ed7a5c6e3d128795c839d6b6960b495b6ad6af6e92f38edf919c84dd2306`. The independent Python and SQLite check passed the downloaded framing, both embedded hashes, and the equivalent restored preview. The runner reverified all served core bytes and exited zero.

## Fresh component replay on 3 December 2026

The WFC 2D browser physically applied Pin Slot, downloaded a 954-byte archive, then restored the pin through the file picker in a clean browser context. Before the edit and fresh import there was no matching color. The edit and the restored pin both rendered RGBA [96, 165, 250, 255] with zero browser errors. The archive SHA-256 is `751acfd4a22919d99ea82530d6db4aea547bcfc0424a3a91caf1a59d95a8890a`. The independent Python and SQLite check verified the framing, hashes and restored result. The browser runner verified the three exact cores before and after the replay and exited zero. The same-component 3D archive check is active on port 6197.

The fresh WFC 3D browser visibly pinned `room-a · room`, exported a 957-byte archive with SHA-256 `760da5224f0dcc971523769da3a94d99c4f7fc74ac34e5637f7852a57f71cb3e`, and used the physical file picker in a clean context. The empty scene restored exactly that one instance with zero browser errors. The independent Python and SQLite check passed. The browser runner verified the exact three served Wasm cores before and after the replay and exited zero.
