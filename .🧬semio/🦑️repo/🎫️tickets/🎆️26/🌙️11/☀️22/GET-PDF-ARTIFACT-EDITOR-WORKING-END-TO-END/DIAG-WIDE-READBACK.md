# Wide read-back failure

`🗑️generated/diag-wide/journey.json` records Open at 5,649 ms, then timeout waiting for the stamp control; a folder read-back failed before stamping. `🔌️PluginRuntime/🔁️turn-settle/🟦️.ts:500–503` requires a patch for each requested surface among the current turn results; one idle turn with no `2:pdf.thumbnails` patch fails even if an earlier surface existed. The thumbnail body is authored in `✏️editor/🖼️page/🔭️view/🖼️thumbnails/🦀️.rs`, but the retained log does not show why this turn emits no patch. A prior intake rejection can present similarly; `🔌️PluginRuntime/🧺️handle-ui-intake/rejection.ts` records that historical failure mode, not proof of it here.

`🏪️store/👷️worker/📁️folder/🟦️.ts:81–115` compares the polled archive with the worker held archive; if held is null or bytes differ it emits `documentArchiveReplaced`. `🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts:144–177` routes that event to `entry.readBack.archive` and merge; failure calls detach and closes the session at lines 160–171. Thus a replacement/read-back is attempted, but the result does not establish whether the poll was a self-write echo, first attachment load, or external change.

Discriminating trace: record poll bootstrapped/held-present and byte hashes, revision, archive producer, requested surface ids, previously installed surface generation, every guest patch id and intake rejection during merge/refresh. If it is a byte-identical self-origin readback, suppress only after authoritative byte/revision comparison; if a live surface is unchanged, establish that it is installed for the same document generation before accepting it, rather than weakening missing-surface checks globally. No build or test was run.


## Same-shell hop traces

Both traces read always-on browser User Timing measures. The old guest installed `2:pdf.thumbnails` revision 1 at 7,154 ms. Its later g14 thumbnail render consumed 8,389,562 of 8,388,608 allowed reconciliation bytes. The diagnostic guest's first six-surface refresh started at 6,980 ms and installed revisions for page, view, object, artifact panel and history panel. It returned idle without a first thumbnail patch. A second six-surface refresh at 7,375 ms accepted zero patches. The earlier conclusion that the old guest passed the preflight holds for one run only. The reported byte-limit fault caused the traced old-guest run to fail its strict gate.

The renderer already exempts installed roots from the first-patch requirement. Thus the diagnostic failure means its host map never received a thumbnail root. The trace establishes the missing first publication and leaves the exact guest refusal unresolved. The source receipts differ in 18 paths. PDF thumbnail generation, the Tree image helper and the retained image window helper are the rendering-path differences.

## Focused native gates

The shared neutral Sheet fixture is in page test unit/🧪️wide-reconcile.json. The direct page assembly test wide_sheet_thumbnail_tree_assembles_every_requested_navigation_row builds 200 pages, renders real thumbnails for a requested 48-row viewport and requires every navigation row. The separate mounted_wide_sheet_publishes_thumbnail_surface_within_its_credit test generates a PDF from the same model, checks the page count with lopdf, then uses the existing real PluginRuntime SurfaceVisible/ACK and shell patch-apply harness before and after the document is mounted. A tree assembly failure and a missing/rejected publisher patch therefore fail at distinct gates. The harness uses the production default surface credit, including its 8 MiB limit; it does not fabricate a smaller substitute. The source-built fixture is not byte-identical to the browser’s PyMuPDF PDF, so an observed native outcome alone cannot establish identical raster payload sizes. Neither new test has run; no second native build was started.


## Earlier-slice fault captured

The `wh-sl2` probe records shell faults before renderer acceptance and covers each sliced turn. It found `ui.surface-render` on thumbnail surface g4. The reconciler requested 8,392,699 bytes at 83 nodes and 2,364 items, above the 8,388,608-byte ceiling. A later idle slice lost that cause from the aggregate error. The raw thumbnail source-byte cap did not account for the retained node, flattening and patch storage.

The updated authoring path uses the reconciler's semantic subtree census plus record storage allowances. The page strip reserves publication credit for navigation independently of its optional artwork. The neutral direct assembly and mounted 200-page harness are in the native test plan. The native source parse passed.

## Full edit, Save and reload on the updated shell

The `fit-200` run used the updated browser shell and the prior captured guest. Open was ready in 5.138 s. Stamping all pages took 22.108 s. The first Save downloaded in 1.748 s, and PyMuPDF confirmed the stamp on each of the 200 pages. The persisted archive was 275,403 bytes with 259,898 history bytes across seven records. This is below the 4 MiB threshold for the memberless archive's paged path.

The reloaded editor reached 478,083 of 478,086 reported work units at about 6.8 s, then remained there for about 176 s. The controls became ready at 188.611 s, with all 200 pages present. The next Save invoked the command but produced no download in 240.003 s. The previous thumbnail renderer also exceeded the surface budget at generation 39. The retained hop ring covers only the final 1.17 s of the Save wait and establishes that command polls continued. It provides no evidence about the reload plateau's last phase or the export job's work. The native PDF Save only publishes an initial checkpoint after 64 KiB of output; pre-output work can therefore be quiet.

The media export watchdog received a progress notification on every status poll, even when the reported value did not move. The updated host reports the initial value and strict increases to its consumer. The focused run passed 32 tests, including the shared status fixture checked with Ajv and XState. The exact guest capture and a diagnostic rerun were queued separately. The diagnostic runner arms the existing guest traces on reload and records the browser's media export poll measurements.

## Guest diagnostic rerun

The `fit-tr` probe reopened the same workflow with the prior guest and its full runtime diagnostic switch enabled at reload. The first Save still passed MuPDF on all 200 pages. The reload timed out before the ready beacon, and the second Save did not start. At 30.981 s the app offered recovery for stalled progress with the stored archive intact. The browser captured 319 MB of diagnostics. The console log is retained as a 3.5 MB gzip with a verified decompressed SHA-256. Repeated archive state rows decoded as Running / HydrateParent, with a hydration owner present and empty history-decoder and replacement slots. The hop summary’s last completed guest call was 1.094 s after reload. Later archive rows show guest work within the instrumented run, consistent with a guest call that remained in flight. The fine-grained receiving trace perturbs timing, so this run establishes the active phase under tracing and does not establish the duration or the cause of the earlier untraced plateau. The next performance check leaves guest tracing off and samples the bounded browser hop aggregate even when reload fails.

## Keyboard and scroll reachability

The `fit-te` 200-page preflight left the strip at rows 1–20 after End and a bottom scroll. The previous guest rejected the attempted thumbnail surface at generation 22, asking for 8,391,992 bytes against an 8,388,608-byte allowance. This browser failure confirms the older release cannot certify end-of-list reachability.

The keyboard regression also failed independently of rendering. A virtual Tree was aligning Home and End with the nearest edge of a long spacer. It also read nested windows' row positions when choosing an outer window spacer. The correction aligns the requested far edge in either reading direction and scopes rows, spacers, and deferred focus to their actual window. Five cases failed before the change. All 107 focused Tree tests passed afterward. The next exact browser preflight checks End, Home, and a physical bottom scroll on the real Pages strip separately.


## Exact candidate measurements

The exact candidate opened the 200-page fixture in 5.721 s and stamped all pages in 20.507 s. The first Save finished in 1.607 s. MuPDF extracted all 200 expected page numbers. After reload, all 200 pages were present at 215.697 s, including five seconds of observation in the test helper. The subsequent Save attempted native export and hit the stall guard at 75.369 s. It collected 22,208 status polls with zero output progress before cancellation. The first output checkpoint is at 64 KiB, so those polls alone cannot establish that preparation stopped. The ownership and available probes are recorded in [R3-WIDE-SAVE-STALL.md](./R3-WIDE-SAVE-STALL.md).

The bounded hop probe measured several 4–5 s worker entries in each ten-second interval through most of reload. Each entry can include follow-up polls inside the worker. The original aggregation retained the configured step ceiling. The next probe records actual poll counts and stop reasons to distinguish a long call from a group of short polls.

The separate keyboard check established that physical scrolling reached page 200 with a decoded preview and zero console faults. End alone left pages 157–186 mounted. The recorded scroll carrier was the Tree itself. Eight rows used 120 px spacing when previews were installed, followed by 24 px text rows and spacers. The measured viewport changed from 883 px to 696 px during the sequence.

## Unedited control

The same 200-page PDF, without the page-number edit, opened in 5.087 s. MuPDF verified all 200 sheets after the first Save finished in 640 ms. Reopen took 7.081 s with the same helper and exact artifact. The longest recorded worker guest measure was 132 ms. The post-reload Save still timed out in native export after 75.313 s. Its 22,648 polls reported zero output progress. The long restore is associated with replaying the bulk edit, while the restored Save failure also reproduces without that edit.


The repeat stamped run reopened in 195.615 s and reproduced the 75.309 s native Save stall. Unlike the original aggregate, this run captured actual internal poll counts. During the long reload interval, multiple worker calls per ten seconds hit the step ceiling with 511 follow-up polls apiece. Individual outer entries took roughly 3.75–4.9 s. The trace establishes sustained worker drive rather than a single long Wasm call. The typed history loader constructs and retires a receiving cursor per forward or inverse mutation. The phase and operation counters are needed to determine how much of the interval that work accounts for.

The source-level keyboard change was also isolated in the real renderer through a browser response override. It corrected final scroll and mounting: End reached offset 170, with rows 171–200 and scrollTop 4800. Focus still ended outside the target row. This isolated probe retains the exact candidate's bytes and changes only the test response.


## Restored Save scale and scheduling

The 32-page unedited control opened in 5.130 s and first saved in 427 ms. After a 7.102 s reopen, Save completed in 12.363 s. MuPDF verified all 32 sheets both times. The restored branch took 15,608 output status polls and published 12,103 bytes on completion. The time awaiting poll replies was 11.905 s of the 12.076 s poll phase.

The 100-page unedited control opened in 4.986 s, first saved in 501 ms and reopened in 7.100 s. Its post-reload Save hit the guard after 75.273 s, with 24,678 polls, 22.562 s awaiting replies and no output checkpoint. The 200-page unedited control had 22,648 polls and 20.117 s awaiting replies in its 75.027 s poll phase.

The host export lifecycle uses a continuation while recent output progress is visible. After 15 seconds without increased output bytes, it uses the longer poll timer. Native Save reports a checkpoint after 64 KiB or on completion. This explains the drop in poll frequency while the job remains below the first output checkpoint. The comparison does not locate the native work within planning, graph proof, emission or a blocked child grant. Two browser-only diagnostics vary the silence deadline and initial poll burst independently. The audited artifact and production timing policy stay unchanged during those probes.

## Keyboard boundary verification

The real Pages leaf arrives without a tabindex. Applying the existing roving policy before focusing lets End land on page 200. Home moves to the Pages heading, which is the first tree node, and Right Arrow enters page 1. This follows the tree keyboard pattern. [W3C Tree View Pattern](https://www.w3.org/WAI/ARIA/apg/patterns/treeview/)

The isolated updated renderer passed those three keyboard actions and a physical bottom scroll with a decoded preview. The final static assembly still needs the same check. A separate unit test confirmed that applying one Tree's roving policy could overwrite the tab stop of an independent child Tree. The ownership correction and 21 focused tests are recorded in [THUMBNAIL-WINDOW-REVIEW.md](./THUMBNAIL-WINDOW-REVIEW.md).


The diagnostic browser run that kept fast continuation polling active completed restored Save for the unedited 200-page file in 72.535 s. It used the exact R3 guest. The browser test substituted a longer burst and observation window in the renderer response only. Native export completed 96,733 status polls in 72.190 s, with 71.245 s spent awaiting replies, then delivered 74,803 bytes in 20 parts. MuPDF verified all 200 sheets and no console faults were recorded. The result establishes that this export can finish and quantifies the round-trip cost. The next implementation should reduce those round trips while retaining the current production guard, expose verified preparation progress, and repeat the default browser gate.

Extending only the test observation deadline to 130 s, with the production 15 s burst unchanged, still produced zero bytes. That run sent 26,272 polls, spent 26.007 s awaiting replies and ended at 130.322 s. This isolates the scheduling effect from the longer diagnostic deadline.

Exact rel5 with the original-fuel/time-bounded Save batching passed both default 200-page exports after reopen. The unedited file went from a 75 s watchdog failure in exact R3 to 884 ms, and the numbered file went from a timeout to 1.102 s. MuPDF verified all pages and all page numbers. The numbered file still spent 199.771 s reopening. Only the producer polling path is verified improved by this build; the separate history restore work is ongoing.
