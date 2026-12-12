import json,sys
cat,dump,path=sys.argv[1:4]
raw=open(path,encoding='utf-8').read()
j=json.loads(raw)
ser=lambda o:json.dumps(o,indent=2,ensure_ascii=False)
roundtrip=ser(j)+('\n' if raw.endswith('\n') else '')
assert roundtrip==raw,f'{cat}: descriptor does not round-trip byte-exact'
machines=json.dumps(json.load(open(dump,encoding='utf-8')),separators=(',',':'),ensure_ascii=False)
for tc in (j['manifest']['topicContributions'],j['contributions']['topicContributions']):
    n=0
    for c in tc:
        if 'machinesJson' in c.get('payload',{}):
            c['payload']['machinesJson']=machines;n+=1
    assert n==1,(cat,n)
open(path,'w',encoding='utf-8').write(ser(j)+('\n' if raw.endswith('\n') else ''))
print(cat,'updated',len(json.loads(machines)),'machines')
