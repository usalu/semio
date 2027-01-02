# Native local-site startup witness

The missing `👓️local-site/🚀️startup/🟦️.ts` now projects held artifact files through the actual shim rewrite and gzip-core-loader transformations, checks source bytes against held inventory, checks output digests against the Vite artifact, and requires the resulting files and attested core contents in the published startup list. Development-only files and native cores are handled separately; release core renaming is recognized.

The first focused run reproduced the missing import. Neutral fixture tests compare Node SHA-256, reject changed and non-start output, compare projected JavaScript with real `copyBrowserArtifacts` output, and verify core renaming and decoded-content mismatch. The focused run passed 3 tests and 6 assertions (20270101T151008762Z-50918-t5anto); the module-only TypeScript check passed (20270101T151008766Z-50917-1zd147). These do not prove a complete native Pages build, packed candidate or installed browser run.
