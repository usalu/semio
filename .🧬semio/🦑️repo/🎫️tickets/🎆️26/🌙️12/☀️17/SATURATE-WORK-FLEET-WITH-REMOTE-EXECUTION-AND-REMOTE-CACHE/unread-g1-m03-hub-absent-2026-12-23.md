# The 15 unread g1-m03 files that the hub does not have

Mesh `read` has no offset: it returns a file whole or answers `too-large`. So they can only be copied on g1-m03 itself.

## On g1-m03, in Terminal
Copies only the paths in `files.txt` into a folder of the store that the hub sees. 2 of them were already gone when read; `rsync` will name them.

```bash
rsync -a --files-from=/Volumes/semio-store/rescue-g1-m03-2026-12-23/files.txt /Users/ueli/Documents/semio/ /Volumes/semio-store/rescue-g1-m03-2026-12-23/tree/
```
Then record the hashes of the originals, so the hub can check the copies:
```bash
cd /Users/ueli/Documents/semio && tr "\n" "\0" < /Volumes/semio-store/rescue-g1-m03-2026-12-23/files.txt | xargs -0 shasum -a 256 > /Volumes/semio-store/rescue-g1-m03-2026-12-23/sha256.txt
```
On the hub the folder is `/Users/Shared/semio-store/rescue-g1-m03-2026-12-23`.

## The files
| bytes | reason | path |
|---|---|---|
| 1122250 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/gc-eviction/dedupe-help-places/change.patch` |
| 1438672 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/native-execution/10-default-semio.patch` |
| 1591116 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/native-execution/9b-remove-nx.patch` |
| 1622784 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/one-catalogue/turn10.patch` |
| 1256076 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/P13.patch` |
| 10258 | missing | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/coalesce-closure.patch` |
| 3389590 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/first-look.patch` |
| 1274010 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/second-look.patch` |
| 1332757 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/after/typescript-leftovers.patch` |
| 1759621 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/red-tests/5-profile-vectors.patch` |
| 1637220 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/outcome-packages/turns/turn10.patch` |
| 1120395 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/resident-promises/land-batch-exits.patch` |
| 3073376 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain/30-slice-2.patch` |
| 1376139 | too-large | `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST/ports/sync-chain/drafts/root-gate-law-ts.patch.wrong-base-do-not-apply` |
| 885358 | missing | `Cargo.lock.orig` |

## Complete answer: a hash list made on g1-m03
Reads only; writes one file into the rescue folder (about 60 MB, nothing on m03's own disk). Estimate: 5 to 20 minutes (4,000 sample files hashed in 2.2 s on the loaded hub, about 4 minutes for 400,000 with a warm cache; a cold disk is slower).

```bash
cd /Users/ueli/Documents/semio && find . \( -name node_modules -o -name target -o -name .git -o -name .cache -o -name .venv -o -name dist -o -name '🗑️generated' \) -prune -o -type f ! -name '.env*' ! -name '*.pem' ! -name '*.key' -print0 | nice xargs -0 shasum -a 256 > /Volumes/semio-store/rescue-g1-m03-2026-12-23/all-sha256.txt
```

With that list the hub compares every file against its checkout, the content store and git, and nothing is left to the write-time rule.
