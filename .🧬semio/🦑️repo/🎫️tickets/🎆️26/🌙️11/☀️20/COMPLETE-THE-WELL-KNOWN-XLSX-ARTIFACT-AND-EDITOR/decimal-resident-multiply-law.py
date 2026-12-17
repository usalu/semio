import json
from pathlib import Path
limbs=[0x5a5a1234,0xffffffff,0xdeadbeef,0x7192]
m=0x1fffffffffffff
value=sum(x << (32*i) for i,x in enumerate(limbs))*m
out=[(value>>(32*i))&0xffffffff for i in range(len(limbs)+2)]
assert value >> (32*len(out))==0
p=Path(__file__).parent/'🗑️generated'/'decimal-fallback'/'boxed'/'multiply-oracle.json'
p.write_text(json.dumps({'limbs':limbs,'mantissa':m,'product':out}))
print(json.dumps({'product':out,'cases':1}))
