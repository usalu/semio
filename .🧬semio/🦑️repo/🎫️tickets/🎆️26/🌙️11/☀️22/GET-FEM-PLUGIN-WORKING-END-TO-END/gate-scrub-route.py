"""🏷️ Names every quiet `return Ok(None)` of the scrub command route with a silent gate (first-wins), within given line ranges."""
import re,sys
for spec in sys.argv[1:]:
    path,rng,tag=spec.rsplit("|",2);a,b=map(int,rng.split("-"))
    lines=open(path,encoding="utf-8").read().split("\n");n=0
    for i in range(a-1,b):
        def sub(m):
            global n;n+=1;return f'{{cx.note_silent_gate("{tag}#{n}",None);return Ok(None)}}'
        lines[i]=re.sub(r"\{return Ok\(None\)\}",sub,lines[i])
    open(path,"w",encoding="utf-8",newline="").write("\n".join(lines));sys.stdout.buffer.write(f"{tag} {n}
".encode())
