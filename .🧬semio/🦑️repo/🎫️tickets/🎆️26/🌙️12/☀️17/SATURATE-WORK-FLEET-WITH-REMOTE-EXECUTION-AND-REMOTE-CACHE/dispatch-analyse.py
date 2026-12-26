import json,sys,collections,re
rows=[json.loads(l) for l in open(sys.argv[1])];rows=[r for r in rows if r.get('table')]
C=collections.Counter
per=collections.defaultdict(C);free=collections.defaultdict(list)
for r in rows:
  for m in r['table']['machines']:
    c=m.get('claim') or {};w=m['worker']
    if w['state']=='absent':k='absent: '+((w.get('why')or{}).get('en') or '')[:70]
    elif c.get('cooldowns'):k='cooldown '+c['cooldowns'][0]['cause']
    elif c.get('claimable'):k='claimable'
    else:
      t=(w.get('why')or{}).get('en')
      if t:
        k='refuse: '+re.sub(r'\d+','N',t)[:90]
      elif (w.get('running') or 0)>=(w.get('concurrency') or 99):k='full'
      elif not c.get('idle'):k='not polling'
      else:k='headroom false'
    per[m['origin']][k]+=1
for o,c in sorted(per.items()):
  print(o,{k:round(v/len(rows)*100) for k,v in c.most_common(7)})
# log
ev=[l for r in rows for l in r.get('log',[])]
print("events",len(ev))
print(C(l.split()[2] for l in ev if ' scheduler ' in l))
for l in ev:
  if any(s in l for s in ('declined','unmatched')):print(l[11:19],l.split('scheduler ')[1][:600])
print(C(re.sub(r'.*by semio-(g1-m\d+)[^:]*: (\S+).*',r'\1 \2',l) for l in ev if ' refused: ' in l))
# offload deltas
for o in sorted(per):
  a=next(m for m in rows[0]['table']['machines'] if m['origin']==o) if any(m['origin']==o for m in rows[0]['table']['machines']) else None
  b=next((m for m in rows[-1]['table']['machines'] if m['origin']==o),None)
  if a and b:
    d={k:b['counters'].get('offload',{}).get(k,0)-a['counters'].get('offload',{}).get(k,0) for k in ('out','refused','fellBack')}
    u={k:b['counters']['unit'].get(k,0)-a['counters']['unit'].get(k,0) for k in ('localHit','remoteHit','miss')}
    s={k:v-a['counters'].get('skipReasons',{}).get(k,0) for k,v in b['counters'].get('skipReasons',{}).items() if v-a['counters'].get('skipReasons',{}).get(k,0)}
    print(o,d,u,'in',b['offloadedIn']-a['offloadedIn'],'ref',b['refused']-a['refused'],s if s else '')
print('counters',{k:rows[-1]['table']['counters'][k]-rows[0]['table']['counters'][k] for k in ('completed','cancelled','refused','retried','offloadRejected','failed','cached') if k in rows[0]['table']['counters']})
