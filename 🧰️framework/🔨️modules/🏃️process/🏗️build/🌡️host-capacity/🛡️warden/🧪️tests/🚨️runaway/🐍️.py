import json,sys
f=json.load(sys.stdin)
out={}
for c in f['cases']:
 n=c.get('largeCount',f['largeCount']); big=100+n*f['largeMegabytes']; sibling=c.get('siblingMegabytes',50); grant=f['grant']; available=c.get('available',f['available']); total=c.get('total',f['total']); danger=min(2048,max(512,total*500//10000)); backing=c.get('compressed',0)+c.get('swap',0); active=c.get('swapOut',0)>=32 and 'compressed' in c and 'swap' in c and backing>=total*7000//10000
 valid=c.get('pressure','critical')=='critical' and (available<danger or active) and not(c.get('stale') or c.get('interactive') or c.get('interactiveAncestor') or c.get('protected') or c.get('nested') or c.get('service') or c.get('neverRoot') or c.get('emptyStart') or c.get('shared') or c.get('excluded')) and big>=max(4096,grant*8,total//4) and big*10000>=(100+big+sibling)*7500
 out[c['name']]=101 if valid else None
out['deep-chain']=1000+5000-((f['total']//4+5)//6)
print(json.dumps(out))
