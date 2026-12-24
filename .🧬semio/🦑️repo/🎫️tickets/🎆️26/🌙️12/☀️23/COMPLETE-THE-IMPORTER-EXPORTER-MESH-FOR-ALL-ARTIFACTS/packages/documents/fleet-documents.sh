#!/bin/bash
# Submits the four artifacts' exchange tests to the fleet, one after another. Usage (repo root): bash fleet-documents.sh <artifact>...
T="$(cd "$(dirname "$0")/../.." && pwd)"
declare_path() {
  case "$1" in
    equation) echo '✏️s/🔌️plugins/➗️mathematical/🗿️artifacts/➗️equation/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️exchange/🧪️tests/🦀️.rs';;
    writer) echo '✏️s/🔌️plugins/✒️writer/🗿️artifacts/✒️writer/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs';;
    playbook) echo '✏️s/🔌️plugins/📖️playbook/🗿️artifacts/📖️playbook/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs';;
    procedure) echo '✏️s/🔌️plugins/📜️imperative/🗿️artifacts/📜️procedure/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🔀️exchange/🧪️tests/🔬️unit/🦀️.rs';;
  esac
}
for a in "$@"; do
  bash "$T/fleet-when-fresh.sh" --on any --seconds=900 --language=en test-file "$(declare_path "$a")" > "$T/packages/documents/🗑️generated/$a-fleet.log" 2>&1
  echo "$a exit $?"
  grep -E '^error|test result|panicked|First failure|^test .*FAILED' "$T/packages/documents/🗑️generated/$a-fleet.log" | cut -c1-300 | head -30
done
