#!/bin/sh
# 🖼️ Renders previews of one asset into `<ticket>/🗑️generated/ball-net/<asset-id>/`: `sh preview.sh <asset-id> <scale> [preview args]`.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️30/VOLLEYBALL-TEACHING-WEBSITE-WITH-5-1-ROTATION-SIMULATION"
id="$1"; scale="$2"; shift 2
mkdir -p "$T/🗑️generated/ball-net/$id"
cd /Users/ueli/Documents/semio && repo tools exec bun -- "🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🎨️depiction/🖨️preview/🟦️.ts" --asset "$id" --style realistic --file "🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🪑️objects/$id/🔣️.json" --scale "$scale" --out "$T/🗑️generated/ball-net/$id" "$@" 2>&1
