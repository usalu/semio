#!/bin/zsh
# 🔎️ Audits the three walks with something on wheels as the catalog has them, inside one grant: audits.sh prints joint limits, wheel heights and speeds and the distance of hand and handle (`audit.ts`).
k="${0:A:h}"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/👤️humans"
cd /Users/ueli/Documents/semio && repo capacity run --memory=500 --language=en -- zsh -c '
repo tools exec bun -- "$1/audit.ts" "$2/traveller-with-rolling-suitcase/🔣️.json" pull-walk --on case-wheel-patch --gap case-handle grip-l
repo tools exec bun -- "$1/audit.ts" "$2/courier-with-hand-truck/🔣️.json" push-walk --on wheel-contact-l wheel-contact-r --gap handle-grip grip-r --gap handle-grip grip-l
repo tools exec bun -- "$1/audit.ts" "$2/worker-with-pallet-jack/🔣️.json" pull-walk --on steer-contact roller-contact --gap tiller-grip grip-r' - "$k" "$C" 2>&1 | grep -v '^\[capacity\]\|^Run \|^Queued\|^Waiting\|^\[tools\]'
