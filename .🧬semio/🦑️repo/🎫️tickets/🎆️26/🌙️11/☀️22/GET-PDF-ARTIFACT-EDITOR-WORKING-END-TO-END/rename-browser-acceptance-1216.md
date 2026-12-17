# RenameKey Browser Acceptance

The focused `rename-en` and `rename-de` handlers now independently exercise the schema-keyed PDF Info entry in the Details tree. They locate the entry by reading the Source snapshot, then target the indexed collection row's `-key` control (`detailsControlId('/info/extra/'+index, 'text').replace(/-text$/, '-key')`). The provider binds that dedicated control to `renameSnapshotKey` with the virtual member path. The earlier `/info/extra/<index>/key` scalar edit remains a separate SetValue witness and does not count as RenameKey.

Each new handler commits Custom → RenamedCustom → FinalCustom, waiting for the separately published scalar after each commit. It saves and checks the final key and absent old keys with pypdf, checks document title and page count with pypdf and PyMuPDF, reopens the PDF, and checks key order and names in Source. This tests browser-visible gesture and persistence. The mounted React regression previously verified RenameKey dispatch and its changing virtual paths; this browser test does not claim an independently captured runtime dispatch event.

With an already running official PDF pane, from the repository root run:

```sh
PDF_PANE_URL=http://127.0.0.1:6260/ PDF_JOURNEY_OUT=rename-focused repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/sweep-views-history.ts rename-en rename-de
```

Use the actual official pane URL if its port differs. The output is under the ticket's `🗑️generated/rename-focused`. This command was not run: no browser or host was started for this change, and the selector and persistence checks are pending the current product run. The matrix gate passed 18 tests in `20261216T101154219Z-56492-osutr7`; Bun parsed the changed TypeScript in `20261216T101249115Z-60466-x2oeo9`. A separate fixture-oracle command was cancelled while waiting for capacity, so it is not a fixture pass.

The standalone input oracle then passed in managed run `20261216T105940418Z-59147-1pjive`. PyMuPDF and pypdf agreed on four pages and the title Prüfbericht, pypdf read Custom as /Value, and both requested replacement names were absent. The authored input fixture passed. The browser action and saved export checks remain pending.

At 20:03 UTC on December 16, managed run `20261216T200329718Z-56742-1rj2ap` passed the official cut and mobile touch authority suites with 7 tests and 63 assertions. The 16-file journey fixture directory remains present. Managed inventory run `20261216T200346528Z-58644-bu29t5` passed its committed manifest audit. It executes no browser steps. Offline third-party dependency verification was submitted as `20261216T200338121Z-57728-ax2f5l` and awaits host capacity. The current browser, saved PDF and connected results depend on the official product publication and were not rerun.

The offline dependency query was stopped with exit 130 before admission to keep the official launch ahead. Earlier managed oracle verification is recorded in the central report. This repeat produced no package verdict.
