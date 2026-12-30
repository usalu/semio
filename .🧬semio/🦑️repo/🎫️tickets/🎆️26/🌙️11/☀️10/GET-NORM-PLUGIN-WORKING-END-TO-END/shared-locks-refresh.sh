#!/bin/sh
# 🔒 Recreates the workspace entries of the hub, norm bridge and fixture-sweep lock files offline (external versions stay), then proves each with --locked.
root=$(pwd); failed=0
run() { name=$1; shift; SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype --parallelism=1 --language=en -- "$@" < /dev/null > "$out/locks-$name.txt" 2>&1; code=$?; echo "$name exit $code"; [ $code -eq 0 ] || failed=1; }
out=$1; shift
for folder in "✏️s/🔌️plugins/📕️norm/🏭️bridge" "🌎️hub" "✏️s/🧑‍💻dev/🧹️fixture-sweep"; do
  cd "$root/$folder" || exit 1
  tag=$(printf %s "$folder" | tr -cd 'a-z')
  before=$(shasum Cargo.lock)
  run "$tag-refresh" update --workspace --offline
  run "$tag-locked" metadata --offline --locked --format-version 1
  if [ "$before" = "$(shasum Cargo.lock)" ]; then echo "$tag unchanged"; else echo "$tag changed"; fi
done
exit $failed
