import concurrent.futures,json,pathlib,time,collections
store=pathlib.Path(json.loads(pathlib.Path('.cache/f/machine.json').read_bytes())['storeRoot'])/'v1/origins'
def check(d):
 def age(k):
    try:
        data=json.loads((d/(k+'.json')).read_bytes())
        return 'active' if time.time()*1000-data.get('atMs',0)<125000 else 'old'
    except Exception:return '-'
 return tuple(map(age,['host','worker-activity','inventory','projects','ready']))
with concurrent.futures.ThreadPoolExecutor(12) as pool:
 print('host worker-activity inventory projects ready',collections.Counter(pool.map(check,(p for p in store.iterdir() if p.name.startswith('g')))))
