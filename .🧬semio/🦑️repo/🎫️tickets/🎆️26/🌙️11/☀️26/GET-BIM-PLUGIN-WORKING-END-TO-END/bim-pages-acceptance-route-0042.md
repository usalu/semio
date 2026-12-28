# BIM Pages acceptance route

The BIM declaration uses static local storage at the site root. The publisher writes `.semio-site.json` as its ownership receipt, and `semio-site.json` describes runtime split files. `serveStaticSite` provides the repository's Pages-equivalent HTTP host. Its installed page and worker fetch wrappers reconstruct oversized parts; no service worker is involved. Release cores may be raw or gzip-encoded, according to the build's `SEMIO_STATIC_SITE` setting. Both forms may be split.

After the canonical release and fresh site publication exist, run the acceptance entry point with the exact compiler evidence and source paths (substitute the actual values):

```sh
repo tools exec --light bun -- '<ticket>/bim-acceptance-runner.mjs' --publication release --site '<absolute-fresh-site>' --source-root '<absolute-captured-source>' --source-cut '<captured-source-sha256>' --provenance '<absolute-native-provenance.json>' --component-sha256 '<compiled-component-sha256>' --source '<relative-required-source>'
```

The runner serves that directory for the complete run and closes it on exit. `--site` requires release publication and cannot be combined with `--url`. Repeat `--source` or use `--source-sha256 <sha256>=<relative-path>` for each required source; choose scenarios via the existing runner flags. The managed source cut, compiler provenance, served component receipt, manifest, and pre/post scenario checks remain required. Core verification streams actual parts, checks each content-addressed part and any packed-file receipt, decompresses where applicable, and verifies the transpile receipt's byte count and SHA-256. Browser response checks use the actual static part or direct core paths. The original prototype mode remains available.

Focused tests: `repo tools exec --light bun -- test './<ticket>/bim-acceptance-runner.test.mjs' './<ticket>/bim-static-core.test.mjs'`: 28 passed, receipt `20261227T004213967Z-373-zivdyt`. The neutral core vector checks raw and gzip cores, split and unsplit, corruption, and uses SQLite independently to total part lengths. Browser acceptance against a real compiled Pages candidate remains pending; no substitute production artifact was generated.
