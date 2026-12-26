import re,collections
S='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
import json
for r in ('/private/tmp/l2','/private/tmp/l1'):
    a=open(f'{r}/{S}/🔌️app-assembly/🦀️.rs',encoding='utf-8').read()
    cm=open(f'{r}/{S}/🎮️commands/🦀️.rs',encoding='utf-8').read()
    names=re.findall(r'"(\w+)" as "[\w\-]+" =>',cm)
    print(r[-2:],'ids not mentioned in assembly:',sorted(n for n in names if f'"{n}"' not in a and f'"{re.sub("([A-Z])",lambda m:"-"+m.group(1).lower(),n)}"' not in a))
