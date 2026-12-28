#!/bin/sh
# 🔁️ Runs the tests of the norm repair from `norm-round-trip-stage`, one Cargo command at a time. Only after run 7 and the coordinator's go: `sh <this> <log folder>`.
cd /Users/ueli/Documents/semio || exit 2
logs="${1:?log folder}"
mkdir -p "$logs"
failed=0
run() {
  artifact="$1" package="$2" filter="$3"
  SEMIO_AGENT=norm SEMIO_BUILD_PASS_PLACEMENT=fleet-only nice repo stage cargo "$HOME/.local/share/semio/norm-round-trip-stage" --store=shared --configuration=prototype --language=en -- test --manifest-path "✏️s/🔌️plugins/📕️norm/🗿️artifacts/$artifact/Cargo.toml" -p "$package" --lib -- "$filter" > "$logs/$package-$filter.log" 2>&1
  code=$?
  echo "$package $filter exit $code"
  [ "$code" -eq 0 ] || failed=1
}
run 🫨️en1998 semio-s-artifact-norm-en1998-mutations round_trip
run 🏭️vdi3805 semio-s-artifact-norm-vdi3805-mutations round_trip
run ⚡️din18599 semio-s-artifact-norm-din18599-mutations round_trip
run 🔩️en1993 semio-s-artifact-norm-en1993-mutations round_trip
run 🌬️din16798 semio-s-artifact-norm-din16798-mutations round_trip
run 📇️iso16757 semio-s-artifact-norm-iso16757-mutations round_trip
run 🫨️en1998 semio-s-artifact-norm-en1998-schema-formulas-catalogue effective_frp
run 🫨️en1998 semio-s-artifact-norm-en1998-schema-formulas-catalogue frp_chord_rotation
run 🫨️en1998 semio-s-artifact-norm-en1998-schema-formulas corrected_effective_frp
run 🌬️din16798 semio-s-artifact-norm-din16798-checks german_dwelling
echo "exit $failed"
