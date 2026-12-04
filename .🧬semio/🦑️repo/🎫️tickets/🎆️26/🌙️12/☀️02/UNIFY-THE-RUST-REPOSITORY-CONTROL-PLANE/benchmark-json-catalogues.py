import json
import pathlib
import statistics
import subprocess

generated=pathlib.Path(__file__).parent/'🗑️generated'
routes=json.loads((generated/'json-catalogue-input.json').read_text())
route_keys=sorted({row['operation']+' '+flag for row in routes['operations'] for flag in row['flags']})
paths=subprocess.check_output(['rg','--files','-g','📋️project.json'],text=True).splitlines()
projects=set()
for path in paths:
    try:
        name=json.loads(pathlib.Path(path).read_text()).get('name')
        if isinstance(name,str): projects.add(name)
    except (OSError,ValueError): continue
for kind,keys in [('routes',route_keys),('projects',sorted(projects))]:
    source=json.dumps(dict.fromkeys(keys,True),ensure_ascii=False)
    times={'before':[],'after':[]}
    for iteration in range(7):
        for label in list(times)[::1 if iteration%2==0 else -1]:
            try:
                run=subprocess.run([generated/f'json-catalogue-{label}'],input=source,text=True,capture_output=True,timeout=3)
                if run.returncode: print(kind,label,'refused',run.stderr[-200:]);continue
                count,_,_,duration,_=run.stdout.split()
                assert int(count)==len(keys)
                times[label].append(int(duration))
            except subprocess.TimeoutExpired: print(kind,label,'exceeded three seconds')
    print(kind,len(keys),{label:statistics.median(values) if values else None for label,values in times.items()},flush=True)
