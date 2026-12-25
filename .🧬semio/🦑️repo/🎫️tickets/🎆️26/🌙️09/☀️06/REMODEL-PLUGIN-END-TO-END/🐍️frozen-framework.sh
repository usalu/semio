#!/bin/sh
# 🧊️ Brings the sources under work into the frozen framework copy that the remodel tests build against, so that half-synchronised framework changes cannot stop them. Sourced by the ticket's Cargo scripts from the repo root; sets $frozen.
# SEMIO_REMODEL_GOOD=1 builds the last remodel sources whose editor test compiled (~/.rb/good) instead of the live ones, for checks of framework changes.
# The copy lives in ~/.rb: the shared worktree clears unknown folders in ~/.l when the disk fills up.
frozen="$HOME/.rb/rm"
[ -d "$frozen/✏️s" ] || { echo "frozen copy ~/.rb/rm is missing" >&2; exit 3; }
for owned in "✏️s/🔌️plugins/📸️remodel" "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🎥️mp4" "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📸️jpg"; do
  source="$owned"; [ "$SEMIO_REMODEL_GOOD" = 1 ] && [ -d "$HOME/.rb/good/$owned" ] && source="$HOME/.rb/good/$owned"
  # 📌️ ~/.rb/work/base holds the remodel sources all tracks build on while another machine rewrites the importers in live; landings go there and to live.
  [ "$SEMIO_REMODEL_GOOD" != 1 ] && [ -d "$HOME/.rb/work/base/$owned" ] && source="$HOME/.rb/work/base/$owned"
  /usr/bin/rsync -a --checksum --delete --exclude node_modules --exclude target --exclude '🗑️generated' "$source/" "$frozen/$owned/" || exit 3
done
# ✋️ A folder being rewritten can be held: 🐍️hold-sources.sh keeps its last working version, and every build uses that one, except the builds of the holder (SEMIO_HOLDER=<name>).
holds="$HOME/.rb/holds"
for hold in "$holds"/*; do
  [ -d "$hold/files" ] || continue
  [ "$(basename "$hold")" = "$SEMIO_HOLDER" ] && continue
  /usr/bin/rsync -a --checksum --delete "$hold/files/" "$frozen/$(cat "$hold/path")/" || exit 3
done
# 🧵️ SEMIO_TRACK=<name> lays the changed remodel files of one work track (~/.rb/work/<name>/new, repo-relative) over the copy; the next build's sync from live removes them again.
if [ -n "$SEMIO_TRACK" ]; then
  [ -d "$HOME/.rb/work/$SEMIO_TRACK/new/✏️s/🔌️plugins/📸️remodel" ] || { echo "track $SEMIO_TRACK has no remodel files" >&2; exit 3; }
  /usr/bin/rsync -a --checksum "$HOME/.rb/work/$SEMIO_TRACK/new/✏️s/🔌️plugins/📸️remodel/" "$frozen/✏️s/🔌️plugins/📸️remodel/" || exit 3
fi
