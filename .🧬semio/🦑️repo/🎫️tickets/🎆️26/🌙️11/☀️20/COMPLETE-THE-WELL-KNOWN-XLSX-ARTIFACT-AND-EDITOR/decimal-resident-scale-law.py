import json
from pathlib import Path
value=5**100
limbs=[]
while value:
 limbs.append(value & 0xffffffff)
 value >>= 32
print(json.dumps({'power':100,'limbs':limbs}))
Path(__file__).parent.joinpath('🗑️generated','decimal-fallback','boxed','scale-oracle.json').write_text(json.dumps(limbs))
