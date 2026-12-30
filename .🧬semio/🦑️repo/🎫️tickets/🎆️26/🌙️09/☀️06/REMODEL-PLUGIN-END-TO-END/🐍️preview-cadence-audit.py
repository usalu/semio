from math import ceil
limit=4096
for count in (4095,4096,4097,5000,8191,8192,8193):
 step=max(1,ceil(count/limit))
 actual=len(range(0,count,step))
 oracle=min(count,limit)
 print(f"points={count} stride={step} sampled={actual} even_capacity={oracle}")
for views in (1,36,48,49,100):
 stride=max(1,ceil(views/48))
 emits=[n for n in range(1,views+1) if n==views or n%stride==0]
 print(f"views={views} dense_publications={len(emits)} final={emits[-1]}")
