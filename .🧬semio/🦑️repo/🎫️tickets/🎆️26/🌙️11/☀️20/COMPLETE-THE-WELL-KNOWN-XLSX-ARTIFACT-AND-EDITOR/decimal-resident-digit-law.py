import json
from pathlib import Path
value=int('123456789012345678901234567890123456789')
limbs=[]
while value:
 limbs.append(value & 0xffffffff)
 value >>= 32
print(json.dumps({'digits':39,'limbs':limbs}))
Path(__file__).parent.joinpath('🗑️generated','decimal-fallback','boxed','digit-oracle.json').write_text(json.dumps(limbs))
