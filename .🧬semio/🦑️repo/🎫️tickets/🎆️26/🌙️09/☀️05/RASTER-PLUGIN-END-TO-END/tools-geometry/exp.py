import pathlib,difflib,sys
rel='🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🔁️succession/🧪️tests/🟦️.ts'
f=pathlib.Path(rel); old=f.read_text(encoding='utf-8')
a='(fixture.run.stocks - 1) / 2);'; assert old.count(a)==1
new=old.replace(a,'(fixture.run.stocks - 1) * (policy.lowWaterDenominator - policy.lowWaterNumerator) / policy.lowWaterDenominator);')
f.write_text(new,encoding='utf-8')
t=pathlib.Path(sys.argv[1]); p=t/'stock-renewal-early-on-l2n.patch'
base=p.read_text(encoding='utf-8'); p.write_text(base+''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel)),encoding='utf-8')
import hashlib
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); n=p.name[:-6]
q='"cancel-after-rebase-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%n,1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')
