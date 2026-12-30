"""🧵️ Adds owner rows (kind source output) to the distribution chunk catalog after the shard heartbeat row."""
import sys
p='/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📇️layout.json'
s=open(p).read();a='      "output": "💓️shard-heartbeat-[hash].js"\n    },\n';assert s.count(a)==1
rows=sys.argv[1:]
for i in range(0,len(rows),3):
    k,src,out=rows[i:i+3];assert src not in s,src
    s=s.replace(a,a+'    {\n      "kind": "%s",\n      "source": "%s",\n      "output": "%s"\n    },\n'%(k,src,out))
open(p,'w').write(s)
