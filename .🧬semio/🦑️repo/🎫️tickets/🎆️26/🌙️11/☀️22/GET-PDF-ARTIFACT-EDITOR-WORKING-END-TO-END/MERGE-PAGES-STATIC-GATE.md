# Merge Pages optional static gate

The ticket-only static plan accepts `--gates merge-pages` and creates two separate jobs, `merge-pages-en` and `merge-pages-de`, both running `sweep-merge-pages-draft.ts` with their own locale argument. The existing annotations, privacy and protected-open gates remain. The static runner reads and fails closed on each merge job's evidence even if the child exits successfully.

The journey requires page 2 of 3 before selecting the public merge control. After file selection it waits for a valid current page with total 5, without assuming which page stays active. It checks the first Save with the two-reader exact page-order/content/media-box oracle, reopens it, waits for total 5 and checks a second Save. The evidence validator requires the exact locale-bound two verdicts, successful fixture/open/picker and both saves, page counts, phase, empty error and console faults, and exact independent-reader output for target, source and both merged PDFs. Line endings are normalized for Windows.

The static plan and evidence Node tests passed: 26 tests in the combined run; the additional evidence test explicitly demonstrates both locale rows rejected by the pre-gate validator and accepted by the current one. The independent Python validator passed all 38 shared evidence vectors, including wrong count/order evidence, missing reader output, missing picker, console fault, mismatched locale and duplicate results. The actual PDF neutral fixture test previously passed with MuPDF and pypdf. Both TypeScript files passed Bun parsing. No browser, product build, release or watcher was run.

After a candidate site is sealed and served, the optional gate can be run from the checkout with:

```text
repo tools exec --light bun -- .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/run-static-acceptance.ts --site <sealed-site-directory> --run merge-pages-proof --gates merge-pages
```

This gate is prepared, not browser acceptance evidence.
