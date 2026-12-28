"""⏱️ Builds check-b7-groups-a-stage and check-b7-groups-b-stage: b7 with the fixture fix, the groups test with limits that stretch with the load like its neighbour, one half of the cases each. For checks only, never to land. Usage: python3 -I graph-groups-time-stages.py"""
import json,os,shutil
S=os.path.expanduser('~/.local/share/semio/');D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/';p=D+'♻️groups/🟦️.ts'
main=open('/Users/ueli/Documents/semio/'+D+'🟦️.ts',encoding='utf8').read();line=[l for l in main.split('\n') if 'stretchedBudgetMillisecondsV1' in l and l.startswith('import')][0]
import re;spec=re.search(r'from\s*"([^"]+)"',line)[1];path=os.path.relpath(os.path.normpath(os.path.join(D,spec)),D+'♻️groups')
cases=json.load(open(S+'check-b7-graph-stage/tree/'+D+'🧫️fixtures/🔣️.json')) if os.path.exists(S+'check-b7-graph-stage/tree/'+D+'🧫️fixtures/🔣️.json') else None
for half in 'ab':
    T=S+f'check-b7-groups-{half}-stage';assert not os.path.exists(T);shutil.copytree(S+'check-b7-graph-stage',T,copy_function=shutil.copy)
    f=T+'/tree/'+p;t=open(f,encoding='utf8').read();assert t.count('bodyMilliseconds:120000')==3 and t.count(',110000,')==3,(t.count('bodyMilliseconds:120000'),t.count(',110000,'))
    t=t.replace('bodyMilliseconds:120000','bodyMilliseconds:stretchedBudgetMillisecondsV1(120000)').replace(',110000,',',stretchedBudgetMillisecondsV1(110000),')
    assert t.count('for(const scenario of cases.groups)')==1;t=t.replace('for(const scenario of cases.groups)',f'for(const scenario of cases.groups.filter((_:unknown,index:number)=>index%2==={0 if half=="a" else 1}))')
    t=t if 'import {stretchedBudgetMillisecondsV1}' in t else re.sub(r'\A((?:/\*\*.*?\*/\n)?)',lambda m:m[1]+f'import {{stretchedBudgetMillisecondsV1}} from "{path}";\n',t,count=1,flags=re.S)
    open(f,'w',encoding='utf8').write(t);d=json.load(open(T+'/stage.json'));d['id']=f'check-b7-groups-{half}-stage';d['title']=f'CHECK ONLY, never to land: b7, fixture fix, groups test with load limits, half {half}';json.dump(d,open(T+'/stage.json','w'),ensure_ascii=False,indent=2);print(T[-26:],path)
