#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
export BULK_CWD="C:/semio/🧰️framework"
"$D/bulk-law.sh" "$G/d-persistent.log" -p semio-framework-value-persistent --no-fail-fast
"$D/bulk-law.sh" "$G/d-retirement.log" -p semio-framework-value-retirement --no-fail-fast
