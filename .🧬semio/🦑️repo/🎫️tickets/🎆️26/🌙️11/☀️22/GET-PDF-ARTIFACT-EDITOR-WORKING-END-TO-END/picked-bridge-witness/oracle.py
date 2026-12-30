"""🧪 Independently audit custody transition fixtures as a single-owner state machine."""
import json
from pathlib import Path
cases=json.loads((Path(__file__).parent/'cases.json').read_text(encoding='utf-8'))
for case in cases:
    owner='input'
    revoked=False
    terminal=0
    for command, expected, target in case['steps']:
        operation, _, detail=command.partition('-')
        if operation=='cancel':
            revoked=True
            observed='cancelled'
        elif operation=='retire':
            observed='already' if owner=='none' else 'denied' if detail=='denied' else 'retired'
            if observed=='retired':
                owner='none'
                terminal+=1
        elif revoked:
            observed='cancelled'
        elif detail and detail!='denied':
            revoked=True
            observed='stale'
        elif detail=='denied':
            observed='denied'
        elif (operation,owner)==('donate','input'):
            observed='moved';owner='bridge'
        elif (operation,owner)==('admit','bridge'):
            observed='moved';owner='decoder'
        elif (operation,owner)==('turn','decoder'):
            observed='progress'
        elif (operation,owner)==('publish','decoder'):
            observed='published'
        else:
            raise AssertionError((case['name'],command,owner))
        assert (observed,owner)==(expected,target),(case['name'],command,observed,owner)
        assert terminal<=1
print(len(cases),'independent single-owner transition cases passed')
