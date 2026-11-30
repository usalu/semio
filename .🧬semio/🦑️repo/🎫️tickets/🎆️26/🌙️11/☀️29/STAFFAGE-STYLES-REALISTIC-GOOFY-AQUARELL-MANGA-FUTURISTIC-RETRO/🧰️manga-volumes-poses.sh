#!/bin/sh
# 🤸️ Previews the manga 3D models in a pose and a clip each and keeps the contact sheets under 🗑️generated/manga-volumes-poses.
HERE="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$HERE/🗑️generated/manga-volumes-poses"
shot() {
  SLUG="$1"; NAME="$2"; shift 2
  sh "$HERE/🧰️manga-volumes-preview.sh" "$SLUG" "$@" --px-per-mm "${PX:-16}" | grep -E "^==|validators|envelope pose|issue|volume-"
  cp "$HERE/🗑️generated/styled-3d/manga/$SLUG-contact.png" "$HERE/🗑️generated/manga-volumes-poses/$SLUG-$NAME.png"
}
case "${1:-all}" in
  human|all) shot standing-adult pointing --pose pointing; shot standing-adult arms-crossed --pose arms-crossed; shot standing-adult fanning --clip fanning --t 0.4 ;;
esac
case "${1:-all}" in
  cat|all) PX=30 shot domestic-cat sitting --pose sitting-tail-wrapped; PX=30 shot domestic-cat walk --clip walk-cycle --t 0.3; PX=30 shot domestic-cat play-bow --pose play-bow ;;
esac
case "${1:-all}" in
  rest|all) PX=5 shot apple-tree gale --pose gale-windfall; PX=5 shot apple-tree gust --clip gust --t 0.5; PX=8 shot city-car bonnet --pose bonnet-open; PX=8 shot city-car drive --clip drive-by --t 1; PX=8 shot street-lamp sway --clip pole-sway-in-gust --t 0.5; shot cafe-chair tip --clip tip-back --t 0.5 ;;
esac
