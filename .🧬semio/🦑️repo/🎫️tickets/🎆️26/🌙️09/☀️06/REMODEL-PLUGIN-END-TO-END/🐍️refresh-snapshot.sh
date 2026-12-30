#!/bin/sh
# 📸️ Brings the frozen build copy up to date with the release source, so that edits during a build cannot break it.
set -eu
rsync -a --delete --exclude /.cache --exclude target --exclude .DS_Store "$HOME/.rb/rc-bdc1/" "$HOME/.rb/snap/"
