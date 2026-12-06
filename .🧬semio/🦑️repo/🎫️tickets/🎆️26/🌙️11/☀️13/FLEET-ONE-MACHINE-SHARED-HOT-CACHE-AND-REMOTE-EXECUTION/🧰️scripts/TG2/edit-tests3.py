from lib import edit
D="🧪️tests/🚫️unanswered-test-file/"
edit(D+"🔣️.json",[
('"a refusal with no verdict from the live tree stays refused"','"a refusal whose live measurement was lost is unverified: not refused as the stage\'s, not a pass"'),
('{"gate": "failed", "liveAsked": true, "why": "unknown", "contains": ["No rule of", "no verdict on the live tree"]}','{"gate": "unverified", "liveAsked": true, "why": "unverified", "contains": ["No rule of", "this is not a verdict on the change"]}'),
])
edit(D+"🐍️.py",[
('"unknown": "no verdict on the live tree", "stage"','"unverified": "this is not a verdict on the change", "stage"'),
('"unknown": "kein Urteil auf dem Live-Baum", "stage"','"unverified": "das ist kein Urteil über die Änderung", "stage"'),
('return {"gate": "failed", "liveAsked": True, "why": "unknown", "contains": [own, TEXTS[row["language"]]["unknown"]]}','return {"gate": "unverified", "liveAsked": True, "why": "unverified", "contains": [own, TEXTS[row["language"]]["unverified"]]}'),
])
edit(D+"🟦️.ts",[
('a file the stage touches never is, and every failing file is named','a file the stage touches never is, a red whose live measurement did not complete is an unverified gate (retried later, never refused as the stage\'s and never a pass), and every failing file is named'),
('type Verdict=Readonly<{gate:"passed"|"failed";','type Verdict=Readonly<{gate:"passed"|"failed"|"unverified";'),
('  if(expected.gate==="failed")expect(actual.text,row.name).toContain(TEST);','  if(expected.gate!=="passed")expect(actual.text,row.name).toContain(TEST);'),
])
