"""🧱️ Lists (or with --apply fixes) every `impl … ArtifactPack for …` block lacking `decode_pack_from_source`, delegating to the trait's owned-buffer helper with the block's own decode option and error types."""
import os,re,sys
ROOTS=["🧰️framework","✏️s","🌎️hub"];apply="--apply" in sys.argv;head=re.compile(r'impl(?:<[^{]*?>)?\s+(?:[\w:]+::)?ArtifactPack\s+for\s+[^{]+\{')
sig=re.compile(r'fn\s+decode_pack_with\s*\(\s*\w+\s*:\s*&\[u8\]\s*,\s*_?\w+\s*:\s*&([\w:]+)\s*\)\s*->\s*Result<\s*Self\s*,\s*([\w:]+)\s*>')
for root in ROOTS:
  for d,_,fs in os.walk(root):
    if "/." in d or "node_modules" in d:continue
    for f in fs:
      if not f.endswith("🦀️.rs"):continue
      p=os.path.join(d,f);s=open(p,encoding="utf8").read()
      if "ArtifactPack" not in s:continue
      out=[];pos=0;changed=False
      for m in head.finditer(s):
        i=m.end();depth=1
        while depth:
          c=s[i];depth+=c=="{";depth-=c=="}";i+=1
        block=s[m.start():i]
        if "decode_pack_from_source" in block:continue
        g=sig.search(block);line=s.count("\n",0,m.start())+1
        print(f"{p}:{line}: {'ok' if g else 'NO-SIG'} {m.group(0)[:90]!r}")
        if apply and g:
          ins=f" fn decode_pack_from_source<S:semio_framework_value::ByteReadSource+?Sized>(source:&S,options:&{g.group(1)})->Result<Self,{g.group(2)}>{{Self::decode_pack_from_source_owned(source,options)}}\n"
          out.append(s[pos:i-1]+ins);pos=i-1;changed=True
      if changed:
        out.append(s[pos:]);open(p,"w",encoding="utf8").write("".join(out))
