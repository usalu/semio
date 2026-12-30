import json
from pathlib import Path
import jsonschema
rows = json.loads(Path(__file__).with_name('interaction-admission-interleavings.json').read_text())
jsonschema.validate(rows, {'type':'array','minItems':1,'items':{'type':'object','required':['name','actions','queue','accepted'],'additionalProperties':False,'properties':{'name':{'type':'string'},'actions':{'type':'array','items':{'enum':['reserve','capture','bind','bind-foreign','bind-foreign-source','queue','publish','cancel','replace','remove','recreate','document-change','navigator-change']}},'queue':{'type':'boolean'},'accepted':{'type':'boolean'}}}})
for row in rows:
    reserved = lease = bound = queued = cancelled = accepted = False
    version, captured = 0, None
    document, navigator = 0, 0
    captured_document, captured_navigator = None, None
    for action in row['actions']:
        if action == 'reserve': reserved = True
        elif action == 'capture':
            lease, captured = reserved, version
            captured_document, captured_navigator = document, navigator
        elif action == 'bind': bound = reserved and lease and not cancelled and captured == version
        elif action in ('replace', 'remove', 'recreate'): version += 1
        elif action == 'cancel': cancelled = True
        elif action == 'document-change': document += 1
        elif action == 'navigator-change': navigator += 1
        elif action == 'queue': queued = bound and not cancelled
        elif action == 'publish': accepted |= queued and not cancelled and captured == version and captured_document == document and captured_navigator == navigator
    assert (queued, accepted) == (row['queue'], row['accepted']), row['name']
print(f"{len(rows)} interleaving cases passed")
