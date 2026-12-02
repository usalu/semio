#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
export BULK_CWD="C:/semio/🧰️framework"
"$D/bulk-law.sh" "$G/b-persistent.log" -p semio-framework-value-persistent --lib -- retire_tests
"$D/bulk-law.sh" "$G/b-controlled.log" -p semio-framework-value-retirement --test controlled-retirement
"$D/bulk-law.sh" "$G/b-retirement-all.log" -p semio-framework-value-retirement --no-fail-fast
"$D/bulk-law.sh" "$G/b-persistent-all.log" -p semio-framework-value-persistent --no-fail-fast
