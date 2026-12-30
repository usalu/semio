# File New creates a blank Layout

The existing File → New command is visible as **New** in English and **Neu** in German. Its browser shortcut is **Alt+N**, distinct from Layout's **Add Page**. The ShellHost offers it to an editor with an artifact schema, and standalone Layout uses the browser's data directory through IndexedDB. The command creates a separate app instance, requests the empty-example ID, attaches the returned archive, records it in the local catalogue and adopts its windows. The old instance settles work and persists its document before it retires.

The Layout editor supplied only a reference birth, which produces the two-page Demo. The framework's default empty-example birth delegated to that reference. A user who chose **New** consequently started with Demo content under an Untitled catalogue entry. Selecting **Blank Layout** from the example picker or visiting the explicit Blank URL used a separate named example path and did produce the empty A4 page.

The live Layout editor now overrides exactly the empty-example birth and reads the same authored Blank DSL through Layout's existing snapshot codec. The reference birth still produces Demo. The generic creation, persistence, naming, release and cancellation paths are unchanged. The held proof-of-concept cuts predate this change.

## Verification

The neutral fixture in the editor companion covers the empty catalogue ID, independently measured 210 × 297 mm page, 36 pt margins, frame/story/link counts, and the unchanged Demo reference. Its Rust test calls the framework adapter actually used by the reserved File New route, compares the empty and named Blank snapshots and checks the Demo reference. The Chevrotain witness verified the authored DSL geometry, empty rows and route ownership, failed only on the absent live hook before the change and passed afterward (`20261227T113123886Z-34266-pe1iix`, `20261227T113133078Z-34611-4adl85`). The repository's Rust tree-sitter grammar parsed all three edited Rust files (`20261227T113818411Z-52883-fchd5v`). The full application Rust test and Chromium journey need a live-source build.

## Chromium acceptance

1. Use a fresh browser profile at standalone Layout with `?plugin=layout&example=demo` and desktop width 1440. Wait for the Blueprint canvas. Create or edit one frame in Demo, using an unmistakable coordinate or story marker. Commit the control with Tab. Open **File** at `[id="ui.menuBar.file"]`, choose the **Save** menuitem and wait for the local document to appear. Capture the visible Blueprint `[data-surface-window-kind-id="layout-blueprint"]:visible` document id through `data-surface-document-id`, plus the saved frame/page IDs or story marker.
2. Click **File** and choose the exact **New** menuitem. At compact widths, the visible trigger is `[id="ui.menuBar.compact"]`, followed by the **File** submenu and **New**. Keyboard coverage uses Alt+N with a canvas or noneditable shell control focused. Verify the newly shown Blueprint has a different document id, and Preview agrees with it. Verify the Artifact tree has only `layout-document.page.page-1` and zero frame rows. An SVG export should report approximately `595.2755905511812pt × 841.8897637795276pt` and no Demo frames.
3. Use **File → Recent Documents…** or Mod+O. In `[data-semio-documents]`, verify two distinct rows with the two captured `[data-document-open]` values and `aria-current="true"` on the new document. Click the original's row and wait for its captured Blueprint id. Confirm the committed original marker and verify the blank document can be reopened without acquiring that marker. Then reload without an explicit example query to exercise startup recall and confirm both entries remain in Recent Documents.

Standalone persistence refuses a write whose identity is already present rather than overwriting a kept entry. The separate durable identities and saved marker in this journey are the acceptance evidence for preservation.

The [Chromium journey](./pages-file-new-journey.mjs) implements this acceptance against a standalone URL. It saves a unique Demo story marker, opens File → New, verifies distinct Blueprint and Preview document identities, and reads the downloaded blank A4 SVG with JSDOM using the Rust test's shared neutral fixture. It reopens both kept entries, reloads without the example query, verifies startup recalls Blank, and reopens the original again to confirm the same marker. The journey writes the SVG and its report under this ticket's generated directory.

```text
repo capacity run --memory=1536 --cpu=1 -- repo tools exec --light --language=en bun -- './.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/pages-file-new-journey.mjs' http://127.0.0.1:<port>/
```

Node parsed the journey (`20261227T114511973Z-80268-7t5llr`). Its media oracle accepted exact A4 and rejected rounded dimensions, extra Demo ink, and a shifted viewBox (`20261227T114511976Z-80269-5ob1cq`). Chromium was kept off the current native release path and this journey still needs a build containing the live File New fix.
