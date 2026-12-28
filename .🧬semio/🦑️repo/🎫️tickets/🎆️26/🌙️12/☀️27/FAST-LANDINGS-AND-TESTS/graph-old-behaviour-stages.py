"""🕰️ Builds check-graph-old-1..4-stage: live's graph clean-up with only the one-line fixture repair, live's own groups test in four parts with limits that stretch with the load. For checks only. Usage: python3 -I graph-old-behaviour-stages.py"""
import hashlib,json,os,re
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';D='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🧾️closures/🧪️tests/';p=D+'♻️groups/🟦️.ts'
G=json.load(open(S+'graph-fixture-stage/stage.json'));k=next(iter(G['bases']));fix=open(S+'graph-fixture-stage/tree/'+k,encoding='utf8').read();sha=lambda t:hashlib.sha256(t.encode()).hexdigest();base=open(R+k,encoding='utf8').read();assert sha(base)==G['bases'][k]
o=open(R+p,encoding='utf8').read();cases=json.load(open(R+D+'🧫️cases.json'))['groups'];parts=[['complete','new-generation','cancel-after-commit','manifest-changed'],['member-changed','ancestor-changed','new-member'],[],['known-missing-pack','unindexed-pack','member-indexed-pack','member-unlisted-pack','member-unindexed-group']]
assert sorted(sum(parts,[]))==sorted(cases),set(cases)^set(sum(parts,[]))
line=[l for l in open(R+D+'🟦️.ts',encoding='utf8').read().split('\n') if 'stretchedBudgetMillisecondsV1' in l and l.startswith('import')][0];path=os.path.relpath(os.path.normpath(os.path.join(D,re.search(r'from\s*"([^"]+)"',line)[1])),D+'♻️groups')
for n,part in enumerate(parts,1):
    t=o;assert t.count('bodyMilliseconds:120000')==3 and t.count(',110000,')==3 and t.count('for(const scenario of cases.groups)')==1
    t=t.replace('bodyMilliseconds:120000','bodyMilliseconds:stretchedBudgetMillisecondsV1(120000)').replace(',110000,',',stretchedBudgetMillisecondsV1(110000),').replace('for(const scenario of cases.groups)','for(const scenario of cases.groups.filter((name:string)=>'+json.dumps(part)+'.includes(name)))')
    if n!=3:
        a='\nregisterIsolatedBuildTestV1(fileURLToPath(import.meta.url),"graph optional group retirement ancestors';assert t.count(a)==1;t=t.replace(a,'\nif(process.env.SEMIO_CHECK_ALL)'+a[1:]);a='for(const scenario of ["settles","foreign-member"])';assert t.count(a)==1;t=t.replace(a,'for(const scenario of process.env.SEMIO_CHECK_ALL?["settles","foreign-member"]:[])')
    t=f'import {{stretchedBudgetMillisecondsV1}} from "{path}";\n'+t;T=S+f'check-graph-old-{n}-stage/';assert not os.path.exists(T);os.makedirs(T+'base')
    for q,b,x in ((k,base,fix),(p,o,t)): os.makedirs(os.path.dirname(T+'tree/'+q),exist_ok=True);open(T+'tree/'+q,'w',encoding='utf8').write(x);open(T+'base/'+sha(b),'w',encoding='utf8').write(b)
    json.dump({"version":1,"id":f"check-graph-old-{n}-stage","lane":"agent","title":f"CHECK ONLY: live's graph clean-up with the fixture repair, part {n}","after":[],"bases":{k:sha(base),p:sha(o)},"deletes":[]},open(T+'stage.json','w'),ensure_ascii=False,indent=2)
print('built',parts)
