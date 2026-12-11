# Play activation artifact identity

The existing Standards receipts could be read from five lane directories, but Play's installed-artifact resolver returned no digest. It looked for the font in a retired source-relative `dist/fonts` path. Play now resolves the font from the same managed product publication as its Vite asset mount. Scoped activation merges use the same staged-artifact resolver as the full pane grid when receipt digests disagree.

The focused test stages two font generations and evaluates the production digest and receipt merge, including a missing-font case. Python `hashlib` reproduces both expected digest values from the language-neutral fixture. The test passed with eight assertions. The five historical lane receipt digests still differ from the artifacts currently on disk. They remain insufficient evidence for current browser acceptance. The managed snapshot is still running.
