
## Root fix (relative directory, no dev gate)

- `💾️state/🟦️.ts`: Binding and Intent store `policy.directory` (`persistent/development`), relative to the parent storage root; comparison is against the same relative form. Schema: Binding/Intent `directory` is `const "persistent/development"`; DataBinding `directory` is `const "data"` (relative to the image root).
- `💾️state/📂️data/🟦️.ts`: data binding compares and writes `policy.dataDirectory`; the device-number gate (`bound.dev!==identity.dev` requiring a remount proof) and the `prior.dev` gate in `🟦️.ts` are removed. Device numbers change on every mount, including within one boot (16777275 to 16777243 for the image, 16777287 to disk19 for the inner volume), so they were never meaningful. Inode and size remain checked; `dev` stays in the records as information only.
- Tests: `🧪️tests/🔬️binding.test.ts` plus new language-agnostic fixture `🧪️tests/🔣️binding-relocation.json` (moved root keeps the binding; absolute or foreign directories refused); `🔣️remount-data.json` and the SQL oracle in `🔬️remount.test.ts` now state ino-only identity; `🟦️.ts` test writes the relative directory. All three files pass via `repo test-file`.

## Live records handcrafted (one-time, no migration code)

- `.cache/b/p/m/persistent-development.json` and `.pending.json`: directory set to `persistent/development`; binding receipt hash updated to the sha256 of the rebound `image.json` (c938363d...).
- `.cache/b/p/m/persistent/development/m/data.binding.json`: directory set to `data`.
- `image.json` ancestry chain (inode list of the old location) refused: "Original Native image ancestry changed". Rebound once with the existing `rebindNativeImageAncestryV1` (movedFrom old `.../b/p/m`, movedTo `.cache/b/p/m`) via `rebind-persistent-ancestry.ts` in the ticket folder; status "rebound".
- Open design note: the binding receipt is a hash of `image.json`, which contains `ancestry`; every relocation rebind therefore changes the hash and invalidates the binding. A later relocation needs the hash recomputed, or the hash should exclude `ancestry`.
