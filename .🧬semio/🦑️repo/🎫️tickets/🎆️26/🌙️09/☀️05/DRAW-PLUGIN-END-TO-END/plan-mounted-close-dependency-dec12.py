"""🧭 Reports a guarded structural rebuild boundary without running a build."""
from pathlib import Path
import hashlib,json
p=Path(__file__).parent
checks={'🗑️generated/draw-materialize-focused-graph.json':'71111b762edb388c79f6aba31e2b686dd69349a35e1318a8ba0a0a6aae32490a','original-effect-return-fuel-ceiling-dec12.DRAFT.patch':'930502b4114a0fc48a36188ca5cf07be781116f6e7cd0131eef31ff956ad0d24','draw-archive-plan-work-quote-dec12.DRAFT.patch':'8059f01d28798c2e963a57e50da3a7c01ddc3301c5c30a42be3408c34ce4b330','draw-snapshot-build-close-receipt-dec12.DRAFT.patch':'377d0de4721a32c9fdf118cfd8210007ba1b9513fbf22a0a9a1b2a71b7e925af'}
for n,h in checks.items():assert hashlib.sha256((p/n).read_bytes()).hexdigest()==h,n
units=json.loads((p/next(iter(checks))).read_text())['graph']['units'];units={x['id']:x for x in units};roots=[i for i,x in units.items() if x.get('name')=='semio_s_artifact_draw_drawing_scene_mounted'];assert len(roots)==1
reachable=set();pending=roots[:]
while pending:
 i=pending.pop()
 if i in reachable or i not in units:continue
 reachable.add(i);pending.extend(d['unit'] for d in units[i].get('dependencies',[]) if d['unit'] in units and units[d['unit']].get('kind')=='library')
affected={i for i in reachable if units[i]['name'] in ('semio_framework_job_context_step','semio_plugin_decl_app')}
while True:
 more={i for i in reachable-affected if any(d['unit'] in affected for d in units[i].get('dependencies',[]))}
 if not more:break
 affected.update(more)
print(json.dumps({'root':roots[0],'reachable':len(reachable),'affected':len(affected),'units':[{'id':i,'name':units[i]['name']} for i in sorted(affected,key=lambda i:units[i]['name'])]},ensure_ascii=False,indent=2))
