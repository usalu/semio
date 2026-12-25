# 🧰️ Sourced with `here` and `manifest` set: completes missing crates, refreshes the lock and defines `build`, which runs Cargo on the live tree or, while placeholders or fill-ins are needed, in the private overlay.
python3 "$here/fetch-missing.py" "$manifest" >&2 || echo "[gis-cargo] some crates have not arrived yet" >&2
refresh() { repo cargo --store=shared --configuration=prototype -- update --workspace "$@" --manifest-path "$manifest" >&2; }
refresh --offline || refresh || echo "[gis-cargo] the lock was not refreshed" >&2
gap="$HOME/Library/Caches/semio-gis-gap-stage"
missing="$(python3 "$here/gap-stage.py" "$PWD" "$gap")" || exit 1
build() {
  if [ "$missing" = 0 ]; then
    repo cargo --store=shared --configuration=prototype --parallelism="${GIS_BUILD_CORES:-3}" -- "$@"
  else
    repo stage cargo "$gap" --store=shared --configuration=prototype -- "$@"
  fi
}
