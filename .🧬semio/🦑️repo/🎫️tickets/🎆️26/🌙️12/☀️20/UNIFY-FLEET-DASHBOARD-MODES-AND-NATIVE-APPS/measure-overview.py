import urllib.request,json,pathlib,collections,time
h={'Authorization':'Bearer '+pathlib.Path('.cache/dashboard/access').read_text().strip()}
before=time.monotonic()
d=json.load(urllib.request.urlopen(urllib.request.Request('http://127.0.0.1:7820/api/codebase',headers=h),timeout=55))
print('seconds',round(time.monotonic()-before,1),'packages',len(d['projects']),collections.Counter(p['freshness']['state'] for p in d['projects']),collections.Counter(p['freshness']['source'] for p in d['projects']))
print('input coverage',sum(bool(p['freshness']['changedAtMs']) for p in d['projects']),'build coverage',sum(bool(p['freshness']['builtAtMs']) for p in d['projects']),'edit observations',sum(bool(w['editingAtMs']) for p in d['projects'] for w in p['workers']))
print('scan',d.get('inputScan'))
