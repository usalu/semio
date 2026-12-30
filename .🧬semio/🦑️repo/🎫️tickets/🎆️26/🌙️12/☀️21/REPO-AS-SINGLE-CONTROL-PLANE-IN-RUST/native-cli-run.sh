#!/bin/sh
T=$(cd "$(dirname "$0")" && pwd)
cd "$T/../../../../../../.."
python3 -I "$T/keep-merge.py" verify
sh "$T/native-cli.sh" check --offline --keep-going -j 2 -p semio-framework-repo-cli > "$T/🗑️generated/native-cli.log" 2>&1
echo "exit $?"
grep -n "memory guard" "$T/🗑️generated/native-cli.log"
python3 -I "$T/show-errors.py" "$T/🗑️generated/native-cli.log" "${1:-900}"
