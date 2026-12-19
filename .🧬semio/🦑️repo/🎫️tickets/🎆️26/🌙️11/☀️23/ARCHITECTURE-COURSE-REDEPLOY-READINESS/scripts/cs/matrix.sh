for cfg in "select 390 0" "keyboard 1440 0" "keyboard 390 0" "mouse 1440 0" "mouse 390 0" "select 1440 1" "mouse 1440 1" "keyboard 390 1"; do
  set -- $cfg
  timeout 200 node select.mjs $1 $2 $3 > "sel-$1-$2-h$3.log" 2>&1
  echo "$cfg exit $?" >> matrix.log
done
