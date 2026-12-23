# 📏️ Links the lists as an executable the way rustc does (all rlibs, dead strip) and prints ld's own peak memory. Usage: TM=<work folder> repo capacity run --memory=<MB> -- bash ld.sh
: "${MODES:=short orig}"
echo 'int main(void){return 0;}' > "$TM/main.c" && cc -c -arch arm64 "$TM/main.c" -o "$TM/main.o" || exit 1
sdk=$(xcrun --show-sdk-path)
for mode in $MODES; do
  /usr/bin/time -l "$(xcrun -f ld)" -arch arm64 -platform_version macos 14.0 14.0 -syslibroot "$sdk" -o "$TM/$mode.out" "$TM/main.o" "@$TM/$mode.rsp" -filelist "$TM/$mode.files" -lSystem -liconv -dead_strip -undefined dynamic_lookup > "$TM/$mode.ld" 2>&1
  echo "$mode rc=$?"
  grep -E 'real|maximum resident|peak memory footprint|^ld:' "$TM/$mode.ld" | head -8
  rm -f "$TM/$mode.out"
done
