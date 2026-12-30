"""📒️ Writes every source path that any journal names, one per line. Reads only. Usage: python3 -I journal-paths.py <out>"""
import glob,re,sys
found=set();pattern=re.compile(r'"path":"([^"\\]+\.(?:ts|tsx|mts|mjs|js|rs)|[^"\\]*Cargo\.toml)"')
for file in glob.glob("/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl"):
    for line in open(file,encoding="utf8",errors="replace"):
        hit=pattern.search(line)
        if hit and not hit[1].startswith((".🧬semio/",".git/",".cache/")):found.add(hit[1])
open(sys.argv[1],"w",encoding="utf8").write("\n".join(sorted(found))+"\n");print(len(found))
