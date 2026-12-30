import json,os
p=os.path.expanduser('~/.cache/semio-wfc/tree2/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧫️fixtures/🎛️action-arguments/🔣️.json')
t=open(p,encoding='utf-8').read()
i=t.index('"cases": [')+len('"cases": [')
t=t[:i]+'\n    {\n      "action": "duplicate-tile",\n      "args": {\n        "id": "roof"\n      },\n      "commandJson": "{\\"DuplicateTile\\":{\\"id\\":\\"roof\\"}}"\n    },'+t[i:]
json.loads(t); open(p,'w',encoding='utf-8').write(t)
