# Browser persistence gap

The current smoke edits the sample, checks, reports, exports and imports in English and German, then closes each newly created browser context without a reload. It can therefore pass while edits exist only in memory. Programming’s static-site roster declares `documentStorage: application`; a release smoke should reload the same page in the same context after the imported space is visible, wait for the Architect shell and assert the imported name and preferred adjacency remain. A new browser context would intentionally lose its isolated local storage and is not the persistence test. This is a missing verification journey, not evidence that persistence is broken. Document creation and keyboard-only navigation are also not exercised by this smoke.

## Release gate

After the edited name has returned through CSV import, the gate waits for the ShellHost's user-visible `data-semio-browser-documents="saved"` status. It reloads in the same context and requires the same packed bootstrap, saved state, imported Space textbox, graph node and previously edited adjacency. Both languages passed on staged and installed synthetic pages under `20261226T233858056Z-73649-pf2r0k`. The real Architect site must exercise the same workflow using its browser document store.

A negative packed fixture writes the edits and shows the saved status, then deliberately ignores that data during application boot. The managed installer refused publication after the save phase and left every checkout file byte-identical under `20261226T233858064Z-73648-0vpqkd`. An earlier synthetic run had an empty, invisible saved-status element, so it stopped before reload. The corrected fixture exposes the same visible localized status as ShellHost.
