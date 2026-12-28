#!/bin/sh
# The partitions test of mesh-read-parts-stage again, after the repair of its check of the temporary folder.
cd /Users/ueli/Documents/semio || exit 2
export SEMIO_REPO_SELF_REINSTALL=off
S="$HOME/.local/share/semio/mesh-read-parts-stage"; F="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🧪️tests/🗂️partitions.test.ts"
nice -n 15 repo stage test "$S" --language en -- "$F"; a=$?
nice -n 15 repo stage typecheck "$S" --language en -- "$F"; b=$?
echo "partitions tests exit $a, typecheck exit $b"; [ $a -eq 0 ] && [ $b -eq 0 ]
