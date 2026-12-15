import os,re,sys
pat=re.compile(r"(fn decode_pack_from_source<S: semio_framework_value::ByteReadSource \+ \?Sized>\([^)]*\)[^{]*\{\n)(\s*if bytes\.is_empty\(\) \{\n\s*return Ok\(Self::default\(\)\);\n\s*\}\n)")
n=0
for top in ("✏️s","🧰️framework"):
    for d,_,fs in os.walk(top):
        if "/target" in d or "node_modules" in d or "/.cache" in d: continue
        for f in fs:
            if f!="🦀️.rs": continue
            p=os.path.join(d,f);s=open(p,encoding="utf-8").read()
            if "decode_pack_from_source<S" not in s: continue
            t,k=pat.subn(r"\1",s)
            if k:
                open(p,"w",encoding="utf-8").write(t);n+=k;print(p)
print("fixed",n)
