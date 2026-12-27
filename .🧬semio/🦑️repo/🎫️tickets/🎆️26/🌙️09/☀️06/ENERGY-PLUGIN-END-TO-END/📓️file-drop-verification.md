# EnergyPlus file drop and reopening

The staged Pages shell accepted a dropped copy of the repository fixture `1ZoneUncontrolled.idf`, completed the EnergyPlus conversion, and displayed the imported Zone One. Its browser-local archive appeared before reload and was still available after reload. The editor reopened its starting model instead of returning to the imported zone. No browser errors were logged.

The stage also accepted the dragover event without drawing a drop-target highlight. The source snapshot used for the staged shell predates the current React drop marking code. It also predates the current shell hook that remembers the last document and its window. The live host current source has both features. Their composition and the actual reopening behavior need to be verified in a complete build of that shell.

Playwright run `20261226T161548279Z-63646-ekfu3r` passed eight checks and failed target highlighting and automatic reopening. The repeatable probe is [file-drop.ts](acceptance/file-drop.ts). It asserts archive persistence and active model restoration separately.

## Drop preview source verification

The live desktop-file listener passed a jsdom replay with two windows and a nested canvas. Hover marked only the window under the event. Moving to the second window cleared the first. Leaving the page, dropping a file, and uninstalling the listener cleared the mark. Text dragged onto the same window did not enter the file path. The file dropped into the normal open callback once. The browser acceptance now checks the computed dashed outline and its removal during both leave and drop.

Both exact renderer file-drop files passed all 20 tests under Vitest and jsdom. The exact local-folder autosave corpus passed all 24 cases under Bun. It covers folder boot and attachment decisions. The specific browser boot workflow still needs a catalog-backed restore check because the stored import and the existing folder autosave follow different paths.

The archive and the active model are separate contracts. The live natural import path records a locally kept archive in the catalog. Browser boot skips last-document recall in `autoAttachLocalFolder` and resolves the autosave-folder attachment separately. The canvas hook’s remembered window ID only applies when the same document is already open. Updating the drop listener and its styling can restore visible drag feedback. It does not by itself add kept-document selection to browser boot.

## Browser candidate

The candidate carrying the live listener was exported and checked in Chromium on run `20261226T163901443Z-99665-53c2u3`. It marked the target and cleared its marker on leaving the page or dropping. The rendered outline was still absent and the imported model still did not reopen automatically. The new bundle contains the marker in its JavaScript and lacks its associated CSS rule in all emitted stylesheets. The manual source overlay does not reach the transitive CSS import. The candidate was kept outside the Pages checkout.

The outline stylesheet now belongs to the natural-file-drop module and loads with its listener. The source-overlay builder resolves supplied relative files even when the pinned snapshot predates them. Both focused renderer test files passed all 20 cases after the move. An independent Bun browser bundle emitted the selector in its CSS output. Full shell run `20261226T165550510Z-28693-l7qo9l` is waiting for host admission before the browser candidate can be tested.

Run `20261226T174059269Z-79355-6mo26f` exercised the installed checkout again. The exact imported archive appeared and survived reload. A second tab opened the starter model and the first tab honored an explicit Demo query while keeping the imported archive. Both tabs remained free of browser errors. The same-tab automatic reopen and visible drop target still failed on that checkout.

Run `20261226T165550510Z-28693-l7qo9l` built the pinned shell with the co-located drop stylesheet. The stylesheet was present in the Vite output and the descriptor-checked candidate preserved the same engine, renderer and resource tree identities. In `20261226T180233657Z-96465-o8nq0u`, Chromium saw a computed dashed outline on drag and confirmed it cleared on leave and drop. The import, exact local archive, fresh-tab startup and explicit Demo selection all passed. The same-tab automatic reopen still failed. The candidate passed the keyboard, full results, bilingual upgrade and offline suites and was installed in `20261226T180628467Z-18478-ae661i`. The installed service worker still cancelled and resumed an in-flight engine fetch in `20261226T180745269Z-23190-09pubs`.

