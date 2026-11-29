import re,sys
t=0;wave=0;last=None
for l in open(sys.argv[1],encoding='utf8',errors='replace'):
    m=re.match(r'\[repo\] still working after (\d+) s',l)
    if m:t=int(m.group(1));continue
    if l.startswith('graph: farm of'):wave+=1;print(f'-- t={t} wave{wave}',l[:60]);continue
    m=re.match(r'\[owners\] owners (\d+) of (\d+) done: (\d+) present, (\d+) fetched from the fleet, (\d+) inferred here \((\d+) running',l)
    if m:
        k=tuple(m.groups())
        if k!=last:print(f't={t:5d} done {k[0]:>4}/{k[1]} present {k[2]} inferred {k[4]} running {k[5]}');last=k
    if l.startswith('[graph-wave]'):print(f't={t} WAVE ROW',l[13:80])
    if 'shared closures primed' in l or 'inferred by' in l or 'waiting for memory' in l and False:print(f't={t}',l[:150].strip())
