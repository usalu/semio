import json
from pathlib import Path
from collections import Counter
root=Path('✏️s/🧑‍💻dev/🧩️catalog/🤖️generated')
rows=json.loads((root/'🔌️plugins.json').read_text())
report=[]
for row in rows:
    path=Path(row['cratePath']).parent.parent/'🔣️.json'
    if not path.is_file():
        report.append((row['pluginId'],row['role'],None,None,None,str(path),'missing descriptor'))
        continue
    desc=json.loads(path.read_text()); manifest=desc.get('manifest',{}); apps=manifest.get('apps',[])
    windows=sum(len(app.get('windowKinds',[])) for app in apps)
    actions=sum(len(app.get('actions',[])) for app in apps)
    issue=[]
    if manifest.get('pluginId')!=row['pluginId']: issue.append('ID mismatch')
    if desc.get('role')!=row['role']: issue.append('role mismatch')
    for app in apps:
        if not app.get('id'): issue.append('app missing ID')
        if not app.get('windowKinds'): issue.append('app without windows')
    report.append((row['pluginId'],row['role'],len(apps),windows,actions,str(path),', '.join(issue)))
print('TOTAL',len(report),*[sum(x[i] or 0 for x in report) for i in (2,3,4)])
print('NO_APPS_PLUGINS',', '.join(x[0] for x in report if x[1]=='plugin' and x[2]==0))
print('NO_WINDOWS_PLUGINS',', '.join(x[0] for x in report if x[1]=='plugin' and x[3]==0))
print('NO_APPS_EXTENSIONS',', '.join(x[0] for x in report if x[1]=='extension' and x[2]==0))
print('ISSUES',[(x[0],x[6]) for x in report if x[6]])
print('TABLE')
for x in report: print('| '+ ' | '.join(str(v) for v in x[:5])+' |')
