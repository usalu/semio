# Staged text-export page progress

The ticket-only `text-page-progress-stage.py` constructs reviewable exact-source candidates in `🗑️generated/text-page-progress/`. No product files were edited. `text-page-progress-schema.json` and `text-page-progress-cases.json` state the wire and independent expected cases. Run the staging script from repository root before the witnesses.

The existing SPG1 frame adds Extract as value 4 without changing the existing numeric assignments. Semantic ordering in the same job ledger is Prepare, Extract, Render, Encode, Package. Extract is valid only for completed < total. Existing SVG, PNG, Print interpretation remains intact. TaskManager obtains localized EN/DE Extract text using the same page display and accessible progress mechanism.

`TextExport` counts successful page consumption, including blank pages. The synchronous `advance` return shape stays unchanged. Its shared `collect_page` now permits the retained worker to advance the final page and return a genuine Progress while the body still belongs to the job. The next normal work step constructs the download. After the last page the optional `page_progress` reports Package 3/3; cancellation checked at entry prevents download construction in that interval. No preview acknowledgment gates work or changes existing throttling.

Visibility is best effort. `work_preview` may return before publishing when its interval has not elapsed or a retained copy/depth/fuel grant is unavailable. The completed download path publishes a generic message, and the ledger does not clear `pageExport` on generic messages. Thus a failed or throttled Package frame can leave an earlier Extract visible until job removal; no assertion here claims guaranteed delivery. When Package is accepted, the existing ledger publishes it in place of Extract. A host-side clear on acknowledged download would require identifying the exact delivery event and testing it separately; it is not staged here.

## Witnesses and limits

- `text-page-progress-native.py --candidate` (run 20261228T163944541Z-24781-smlfb8) extracts exact candidate SPG1, text owner, page-progress method, and retained text branch; explicit stub outer types provide snapshot, resource, and work environment. Native execution and WASI metadata compilation pass; this is not a linked product or WASI runtime test. It checks synchronous return shape, exact extracted retained branch Progress → Package → download, cancellation before download with owned body preserved, blank page, failure integrity, and PNG/SVG/Print controls. Its cancellation guard is a test stub with a structural assertion that the real guard precedes the extracted branch.
- `text-page-ledger.test.ts` against the staged ledger (20261228T164023773Z-28572-uz8rvm): 3 tests, 27 assertions, including accepted Package replacing Extract in the published snapshot, ordering, invalid wire, cancellation, and source fencing.
- Existing page ledger corpus run against staged ledger (20261228T164013567Z-27580-jp67c8): 2 tests, 48 assertions.
- `text-page-ui-check.mjs` with staged `task.tsx` under Bun (20261228T164030744Z-29342-cgak4x): exact EN/DE labels, 0/33/66 display arithmetic, ARIA expressions, and TSX parse. This is not a rendered UI or full TypeScript typecheck.
- Before candidate, native and ledger failed against live source because Extract and its progress method did not exist (20261228T163513080Z-96808-tpwppb and 20261228T163210401Z-78393-tdsbnr). No workspace Cargo build was launched.

## Mounted result

The exact typed Text progress contract, browser ledger, EN/DE renderer and PDF worker were mounted at 20261228T164154058Z-38248-wry2tj while Rel46 still had zero compiler starts. The actual live source passed the extracted text-progress branch and wire controls in 20261228T164209762Z-39859-qgnb6d, both actual ledger suites in 20261228T164219368Z-40975-j2ol1l (5 tests, 75 assertions), and the EN/DE/ARIA TSX check in 20261228T164209777Z-39857-jrd7pt. The existing grant/publication wire controls and exact UTF-8/size checks remained green. Publication stays best effort under the work preview budget. Linked application and real Task Manager observation still await release capacity.

The actual Jco/WASI command fixture matched native Text transitions, framed wire, cancellation and PNG/SVG/Print controls in run 20261228T170120908Z-57517-7phzpd. The fixture still supplies the outer work/job inputs and is not the linked product or browser Task Manager.
