cd "${1:-.}"
N=/Users/ueli/.local/share/semio/node/v24.22.3/bin/node
for r in "w1 8796" "n1 8797" "n2 8797" "w2 8796" "w3 8796" "n3 8797"; do set -- $r
  echo "== u$1 load $(uptime | sed 's/.*averages: //')"
  MAP=127.0.0.1:$2 timeout 200 $N measure.mjs profile-500 http://127.0.0.1:8788/ 2 "" u$1 > u$1.log 2>&1
  grep "open ms\|no object" u$1.log | cut -c1-60
  $N report.mjs u$1.json 2>&1 | grep -E "^(undo|redo|box)"
  $N -e 'const r=require("./u'$1'.json");for(const k of ["undo","redo"])console.log(k,"each",r[k].map(e=>{const d=e.log.find(l=>l[1]==="key"&&l[2].toLowerCase()==="z")?.[0];const p=e.log.find(l=>l[1]==="painted"&&l[0]>d)?.[0];return p&&d?Math.round(p-d):null}).join(" "))' 2>&1 | head -3
done
echo done; date
