# Renderer integration after shared changes

The React entry scan at `20261227T040843990Z-14713-my47l1` traversed 2,013 modules. New unresolved imports cluster around World3d, Document Library and ShellHost, Canvas2d, and other shared renderer work. The bounded AST scan `20261227T040807560Z-96754-eyjvp3` found further literal missing imports in 157 recently changed source and test files with 1,661 path references checked. Both scans were live-tree observations at the stated time. Authored files continued arriving while work was in progress.

The package's browser-save notices are now an English and German data catalogue with a typed selector. This replaces the missing browser-store import in the shared saved state. Seven messages in both languages and the distinct translations match i18next in `20261227T041036887Z-50006-hj9gjh`. The neutral check first failed on the missing source `20261227T041031266Z-48079-5ztl6o` before the new module existed.

The boot entry now has its requested blocked-storage fallback. It installs independent volatile local and session values only where the native getter throws SecurityError. Available native storage keeps its original getter and values. jsdom covers the opaque frame and normal origin, coercion through the Storage methods, isolated values, length, order and removal in `20261227T041127109Z-63307-xe3bgg`. This was a browser-model check rather than a smoke test of the deployed app. The separate IndexedDB document backend keeps its existing behavior.

The row sweep combines list arguments in gesture order and requires common scalar/object options. Different argument shapes or values refuse ambiguous dispatch. The live row recheck keeps the originally selected action scope, verb and version. Eight neutral cases pass in `20261227T041337019Z-98880-s9hpax`, with SQLite independently joining the document IDs. The full UI gesture still requires a candidate.

The actor commit-order source now makes queued user commits wait on the preceding commit for their exact actor, allows nested host effects without holding their parent in a deadlock, and makes subsequent person input wait for both the hold and actor follow-ups. Actor polls yield to the UI and have a cancellable deadline. Five tests pass in `20261227T041541905Z-30643-jfeaeu` including per-instance ordering and three polling fixtures checked with SQLite. Full runtime verification remains pending.

Related notes include [browser document attachments](browser-document-attachment-linkage.md), [World renderer linkage](world-render-linkage.md), and [World view linkage](world-view-linkage.md).

The artifact creation progress source tracks a delayed, monotonic indication and lets cancellation unwind the owning operation. The existing bridge regression confirms that cancelling during program start discards the instance and keeps nothing. The new and existing suites passed 43 cases `20261227T041706762Z-52972-v69m0b`.

Notice rendering reuses the same pure manifest vocabulary resolver as UI labels. Five localization tests passed `20261227T041913643Z-69396-dv8h6b`. The locale menu and first-run chooser use the same English and German data, including the language on each option and locked control behavior. Three rendered DOM cases passed `20261227T042155845Z-78995-hfkmim`.

The tree pointer sweep checks the same tree and action, ignores other pointers and disabled members, and keeps ordinary click and keyboard activation. Four jsdom/SQLite cases passed `20261227T042032733Z-74969-iyw6m8`. A Chromium fixture verified the actual module with a click, an Enter press and a drag back onto its pressed row. The drag produced a single two-row command and did not add a trailing click `20261227T042057036Z-76024-81twd7`.

Work indications start after 150 ms, have independent owners and clear after the last operation. Three neutral tests passed `20261227T042316075Z-82287-170xg5`. Across 11 focused test files, the latest total was 91 tests and 400 assertions `20261227T042708302Z-91297-w82og7`. These checks do not replace the composed Rewriting release smoke.
