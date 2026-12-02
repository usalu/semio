#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
until grep -q "^EXIT" "$G/d-retirement.log" 2>/dev/null; do sleep 20; done
"$D/bulk-fem.sh"
