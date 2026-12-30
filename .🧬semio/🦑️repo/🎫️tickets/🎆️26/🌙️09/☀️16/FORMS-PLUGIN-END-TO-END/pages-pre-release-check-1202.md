# Pages pre-release check

Graph owner `20261228T111650544Z-99297-9u5f9s` finished successfully. The actual `waitForGraphReceiptV1` accepted its receipt and current release package in read-only run `20261228T120217670Z-19143-qr16p3`. The retained descriptor, transpiler and Editor prerequisite receipts below are successful. The Editor-only preview coordinator `20261228T115002897Z-85882-kpf6j2` is not a full release build.

From the semio repository root, the current full coordinator command is:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/current-forms-release.ts 20261227T072124930Z-56466-xsq1ea 20261226T214223746Z-54046-9bk2ky 20261226T211228307Z-40434-w5ltwu 20261228T111650544Z-99297-9u5f9s --build-only
```

It builds the current Forms component and descriptor, then invokes the declared `dev browser-build forms release` owner to prepare its catalog and registry session and build the full Editor-and-Graph distribution, and emits its full-build digest. The coordinator clears inherited `SEMIO_PLUGIN_CATALOG` for this full owner so it selects its checked workspace catalog. The preview and full outputs have separate ownership and output slots; a preview receipt cannot stand in for the full build. Reuse of individual owner-cached inputs remains subject to their own checks. The current distribution router registers `build`, while the preview coordinator asks for `build-preview`; no preview compiler handler exists in the live distribution source, so registration alone cannot repair it. The launcher's `SITE_PLUGIN_CATALOG` translation to `SEMIO_PLUGIN_CATALOG` remains for preview. The newer `repo dev browser-site forms release` owner runs an end-to-end held local-site pipeline and has a separate local-site output and custody contract; it is not shown to satisfy this ticket's full-build witness or publisher without an explicit owner-aligned integration.

The focused route fixture failed on the previous full routing (`20261228T121347470Z-50263-sba0vz`); after the ticket coordinator change, route, Graph custody and full-build witness suites passed nine tests and 62 assertions (`20261228T121414402Z-51395-9ysc2a`). No heavy build or Pages write was made for that change.

After the full build and the actual `forms-native.ts` native gate both finish successfully, place the native gate run ID in a named simple file under this ticket's `🗑️generated`, then run:

```sh
SEMIO_LANGUAGE=en repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/current-forms-release.ts --publish-after <full-build-run-id> <native-run-id-file-name>
```

The publisher verifies the full-build witness and native receipt, packs an isolated preview, discovers and requires every configured Chromium journey, and only then stages the Pages checkout. The native run-file is a filename, not a path; it contains the exact accepted `forms-native.ts` run ID. The user owns commit and push.

At `20261228T120113585Z-16421-86ih67`, the deployment checkout `/Users/ueli/Documents/forms.semio-tech.com` was clean on `⛳wip`, tracking `origin/⛳wip`, with only `CNAME` and `README.md` in its worktree. `CNAME` contains `forms.semio-tech.com`. GitHub Pages API receipt `20261228T120119173Z-16659-pqh6ip` reports legacy publishing from `⛳wip` at `/`, the same verified custom domain and enforced HTTPS. No Pages files or settings were changed.
