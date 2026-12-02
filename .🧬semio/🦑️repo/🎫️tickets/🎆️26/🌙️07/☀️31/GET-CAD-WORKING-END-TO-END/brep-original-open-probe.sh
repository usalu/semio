#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ "${1:-}" != --granted ]; then
  exec sh "$here/admit.sh" 1024 1 sh "$here/brep-original-open-probe.sh" --granted
fi
deps="$here/🗑️generated/inverse-pages-deps"
rustc=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc
set -- --edition=2021 --test -C debuginfo=0 -L "dependency=$deps"
for crate in semio_s_artifact_cad_cad_io:bbd3dee08aa14a39 semio_s_artifact_stdio_semio_brep_snapshot:1a0f3039a28855d2 semio_os_kernel:ec233fc6f23dcd33 semio_framework_value:330a25e4376d925d semio_framework_job:2c6113b81fe1409b semio_framework_artifact_reference:9f7697889e4fce57 semio_os_store_owned_schema_decode:8adf7a92daa8f979 semio_os_spr:940204ac39a6b055 pack:4663b6c45e81eb67; do
  name=${crate%:*}; hash=${crate#*:}
  set -- "$@" --extern "$name=$deps/lib$name-$hash.rmeta" --extern "$name=$deps/lib$name-$hash.rlib"
done
"$rustc" "$@" -o "$here/🗑️generated/brep-original-open-probe" "$here/brep-original-open-probe.rs"
root=$(CDPATH= cd -- "$here/../../../../../../.." && pwd)
export RUST_MIN_STACK=67108864 CAD_BREP_PACK_FIXTURE="$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/✉️base/📚️examples/🧊️solid/🖼️assets/🎒️.pack.semio"
export CAD_BREP_OBJ_FIXTURE="$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🗽️obj/🏅️standards/🔖️3.0/🪆️subsets/📐️geometry/🧪️tests/🧫️fixtures/📦️set-object-applied/⬅️before.obj"
exec "$here/🗑️generated/brep-original-open-probe" --nocapture
