"""🔴️ Builds the check-only stages that must be RED on live: one behaviour-only test of each stage, the same bytes, on live's own text. Usage: python3 -I truth-check-stages.py"""
import json,os,shutil
H=os.path.expanduser('~/.local/share/semio/')
for name,stage,marks in (('nx-red-CHECK-ONLY-stage','copies-have-their-own-nx-folder-stage',('🔗️nx-installation/🧪️tests/🟦️.ts',)),
  ('endings-red-CHECK-ONLY-stage','a-run-that-ends-itself-is-not-finished-stage',('🔚️endings.test.ts',)),
  ('fence-red-CHECK-ONLY-stage','producer-knows-the-fence-stage',('🧾️generation/🧪️tests/🟦️.ts','🏭️producer/🟦️.ts')),
  ('sentence-CHECK-ONLY-stage','refusal-names-its-cause-stage',('🗣️sentence.test.ts','🏷️refusal-cause/🔣️.json')),
  ('optional-CHECK-ONLY-stage','workers-name-what-withholds-stage',('📣️optional.test.ts',)),
  ('stage-types-CHECK-ONLY-stage','stage-typecheck-on-workers-stage',('🔬️typecheck/🟦️.ts','🔬️typecheck/🔣️.json'))):
    bases=json.load(open(H+stage+'/stage.json'))['bases'];paths=[p for p in bases if p.endswith(marks)];assert len(paths)==len(marks),paths
    shutil.rmtree(H+name,ignore_errors=True);os.makedirs(H+name+'/base')
    for p in paths:os.makedirs(os.path.dirname(H+name+'/tree/'+p),exist_ok=True);shutil.copyfile(H+stage+'/tree/'+p,H+name+'/tree/'+p)
    for p in paths:
        if bases[p]:shutil.copyfile(H+stage+'/base/'+bases[p],H+name+'/base/'+bases[p])
    json.dump({"version":1,"id":name,"lane":"agent","title":"Check only, must be red on live: "+stage,"after":[],"bases":{p:bases[p] for p in paths},"deletes":[]},open(H+name+'/stage.json','w'),ensure_ascii=False,indent=2);print(name,len(paths))
