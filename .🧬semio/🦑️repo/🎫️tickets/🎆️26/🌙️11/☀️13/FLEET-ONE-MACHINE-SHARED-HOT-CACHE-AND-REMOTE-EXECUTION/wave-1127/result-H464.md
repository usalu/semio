ready to land: /Users/ueli/semio-wave-sp/1201/H464/stage (READY; stacked on H458 stage; 2 base files edited + 3 new test files)

# Result H464: foreign file reads are sealed inputs, they no longer admit the owner

## Change
- `closeBuildOwnerAdmissionV1` takes a new last parameter `seal?:ForeignReadSealV1` = {produced(file,owner), digest(file)}. For each file an observed owner reads from a foreign root, the owner is admitted (kind `file`, ownership-only as before) only when: the reader is that owner, no `seal` port is given, the reader declares it in `dependencies`, `produced(file,owner)` is true (generated/produced files still need their producer; feed it from H458 `producerIndexV1`), or `digest(file)` is undefined (unsealable content: conservative admit). Otherwise the file stays a member of `files` and its digest is recorded in the new result field `sealedFiles` (path to digest); invalidation is by digest.
- Schema `🧬️schema/🚪️admission.json`: result-level `sealedFiles` (object path to digest string) added; `sealedFiles` entries whose owner ends up admitted anyway are dropped.
- Not wired: no caller passes `seal` yet (wiring at `loadBuildGraphUnpinnedV1`: digest = content hash of the file, produced = H458 producer index lookup). Without it behaviour is unchanged, so the 607-of-611 closure only shrinks once wired.

## Tests (bun, overlay copy, nice 10)
- New `🧪️tests/🔏️sealed-reads` (3 tests) with Python oracle `🐍️.py`: shape 4 observed + 600 foreign reads + 1 produced file. Sealed closure = 5 owners equal to the oracle (legacy 605), 600 sealedFiles with digests, targets of the plan identical to legacy, produced file still admits its producer, unsealable file admits only its own owner.
- Passing: sealed-reads 3, H458 budget 4, frontier 2; the other admission tests 30 pass total; `glob-selection` cannot load (`picomatch` absent in the overlay, environment). tsc not re-run clean-verified: the bunx tsc call printed no admission error (stage-restricted grep).
- Not run: `repo land check`, whole suite, a live graph read.
