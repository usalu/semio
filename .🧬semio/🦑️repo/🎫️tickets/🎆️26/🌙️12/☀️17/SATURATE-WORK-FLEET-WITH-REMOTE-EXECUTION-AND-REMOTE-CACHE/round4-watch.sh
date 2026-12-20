#!/bin/sh
out="$1"; : > "$out"
for i in 1 2 3 4 5 6 7 8 9 10 11; do
 t=$(date -u +%H:%M:%S)
 r=$(env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo fleet why-not-ready --language=en 2>&1)
 n=$(printf '%s\n' "$r" | grep -c "reports setup ready and is registered")
 echo "$t ready=$n" >> "$out"; printf '%s\n' "$r" | cut -c1-230 | sed "s/^/   /" >> "$out"
 sleep 120
done
