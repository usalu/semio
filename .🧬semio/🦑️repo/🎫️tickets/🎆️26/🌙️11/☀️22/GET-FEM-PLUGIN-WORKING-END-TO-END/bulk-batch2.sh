#!/bin/bash
D="$(cd "$(dirname "$0")" && pwd)"; G="$D/🗑️generated/bulk"
export BULK_CWD="C:/semio/🧰️framework"
"$D/bulk-law.sh" "$G/c-controlled.log" -p semio-framework-value-retirement --test controlled-retirement
"$D/bulk-law.sh" "$G/c-persistent.log" -p semio-framework-value-persistent --lib -- retire_tests
