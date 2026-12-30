import hashlib,json,pathlib
cases=json.loads(pathlib.Path(__file__).with_name('page-content-json-framing-vectors.json').read_text())
compact=lambda v:json.dumps(v,ensure_ascii=False,separators=(',',':')).encode('utf-8')
result=[]
for case in cases:
 ops=case['ops'];whole=compact(ops);stream=hashlib.sha256();stream.update(b'[')
 for i,op in enumerate(ops):
  if i:stream.update(b',')
  stream.update(compact(op))
 stream.update(b']');assert stream.hexdigest()==hashlib.sha256(whole).hexdigest()
 result.append({'id':case['id'],'bytes':len(whole),'sha256':stream.hexdigest()})
print(json.dumps(result,separators=(',',':')))
