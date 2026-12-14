import json,sys
G=sys.argv[1]
rows={r['path']:r for r in json.load(open(G+'/classified.json'))}
res=json.load(open(G+'/restore-r1.json'))+json.load(open(G+'/restore-r2.json'))
sh=lambda p:p.replace('🎓️teaching/🏛️architecture/🧍️staffage/','S/').replace('.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️','TK/').replace('GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS','T')
import datetime
f=lambda t:datetime.datetime.fromtimestamp(t).strftime('%m-%d %H:%M')
print('| path | live sha | recovered sha | source (displacing event hlc, origin) | evidence | action | check |\n|---|---|---|---|---|---|---|')
for p,s in res:
    r=rows[p]; h=r['lost']; hl,_,o=h.rpartition('-')
    ev=f"lost file mtime {f(r['lostm'])}, mesh head {f(r['meshT']) if r.get('meshT') else '-'}; live {'= HEAD' if r['live']==r['head'] else 'replica-written 10:47 old content'}"
    print(f"| `{sh(p)}` | `{(r['live'] or '-')[:8]}` | `{r['lostsha'][:8]}` | lost/{h} | {ev} | {s} | {'-' }|")
