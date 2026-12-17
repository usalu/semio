import json,math,struct
from pathlib import Path
rows=[]
for n in [1,8,9,10,17,18,19,767,768,769,770]:
 digits='1'+''.join(str((i*7+3)%10) for i in range(n-1))
 for exp in [-27,-1,0,27]:
  for neg in [False,True]:
   text=('-' if neg else '')+digits[0]+('.'+digits[1:] if n>1 else '')+'e'+str(exp)
   number=float(text)
   bits=struct.unpack('>Q',struct.pack('>d',number))[0] if math.isfinite(number) else None
   rows.append([text,None if bits is None else hex(bits)])
p=Path(__file__).parent/'🗑️generated'/'decimal-fallback'/'boxed'/'batch-corpus.json'
p.write_text(json.dumps(rows))
print(json.dumps({'cases':len(rows)}))
