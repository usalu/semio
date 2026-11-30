"""H278: adds the `claim` operation, its two flags and the `claim` use of --agent to the staged operations catalogue (textual edits, the file keeps its hand formatting). usage: python3 edit-catalog.py <catalog.json>"""
import json,sys
p=sys.argv[1]
s=open(p,encoding='utf8').read()
old_agent='"operations": ["service", "session"], "description": {"en": "service issue: the agent the token is issued to; service revoke: revoke every session of this agent.", "de": "service issue: der Agent, dem die Berechtigung ausgestellt wird; service revoke: widerruft alle Sitzungen dieses Agenten."}}'
assert old_agent in s
new_agent='"operations": ["service", "session", "claim"], "description": {"en": "service issue: the agent the token is issued to; service revoke: revoke every session of this agent; claim: the name that claims, releases or asks (default: the agent of the session).", "de": "service issue: der Agent, dem die Berechtigung ausgestellt wird; service revoke: widerruft alle Sitzungen dieses Agenten; claim: der Name, der beansprucht, freigibt oder fragt (Standard: der Agent der Sitzung)."}}'
s=s.replace(old_agent,new_agent)
force_end='''"description": { "en": "session close: close a session although its owner process is still alive.", "de": "session close: schließt eine Sitzung, obwohl ihr Eigentümerprozess noch lebt." }
    }
  ],'''
assert force_end in s
flags='''"description": { "en": "session close: close a session although its owner process is still alive.", "de": "session close: schließt eine Sitzung, obwohl ihr Eigentümerprozess noch lebt." }
    },
    {
      "name": "--note",
      "value": "required",
      "valueName": "text",
      "operations": ["claim"],
      "description": { "en": "claim add: what the claim is for, shown to every agent that asks for the same files (at most 200 characters).", "de": "claim add: wofür der Anspruch dient, jedem Agenten gezeigt, der dieselben Dateien beansprucht (höchstens 200 Zeichen)." }
    },
    {
      "name": "--fixed",
      "value": "none",
      "operations": ["claim"],
      "description": { "en": "claim release: the edit landed (recorded as fixed instead of released).", "de": "claim release: die Änderung ist gelandet (als erledigt statt als freigegeben vermerkt)." }
    }
  ],'''
s=s.replace(force_end,flags)
op={
 "name":"claim","requires":"none","synopsis":"claim add|release|list|who",
 "summary":{"en":"Declare which files an agent is about to edit and see who else edits what: claims are events (the first claimer wins, a folder with a trailing slash claims everything below it, a claim not refreshed within two hours ends) shared through the fleet store, so agents on other machines see them; repo land and the replica warn when a file they touch is claimed by another live agent.","de":"Erklärt, welche Dateien ein Agent gleich bearbeitet, und zeigt, wer sonst was bearbeitet: Ansprüche sind Ereignisse (wer zuerst beansprucht, gewinnt, ein Ordner mit abschließendem Schrägstrich beansprucht alles darunter, ein innerhalb von zwei Stunden nicht erneuerter Anspruch endet), die über den Flottenspeicher geteilt werden, sodass Agenten auf anderen Rechnern sie sehen; repo land und die Replik warnen, wenn eine Datei, die sie berühren, von einem anderen aktiven Agenten beansprucht wird."},
 "dryRun":False,"progress":False,"cancellable":False,
 "subcommands":[
  {"name":"add","synopsis":"claim add <path>... [--agent=<name>] [--note=<text>] [--json]","summary":{"en":"Claim the files or folders before editing them: every path nobody else holds is claimed (or refreshed), every path another agent holds is refused naming the holder, how long it holds, its ticket and note (exit 1).","de":"Beansprucht die Dateien oder Ordner vor dem Bearbeiten: jeder Pfad, den niemand sonst hält, wird beansprucht (oder erneuert), jeder Pfad, den ein anderer Agent hält, wird abgelehnt und nennt den Halter, wie lange er ihn hält, sein Ticket und seine Notiz (Exit 1)."}},
  {"name":"release","synopsis":"claim release <path>... [--fixed] [--agent=<name>] [--json]","summary":{"en":"Free the claims of the calling agent on these paths (--fixed when the edit landed); paths it does not hold change nothing.","de":"Gibt die Ansprüche des aufrufenden Agenten auf diese Pfade frei (--fixed, wenn die Änderung gelandet ist); Pfade, die er nicht hält, ändern nichts."}},
  {"name":"list","synopsis":"claim list [--json]","summary":{"en":"List every live claim with path, holder, minutes, ticket and note.","de":"Listet jeden aktiven Anspruch mit Pfad, Halter, Minuten, Ticket und Notiz auf."}},
  {"name":"who","synopsis":"claim who <path>... [--agent=<name>] [--json]","summary":{"en":"Say who edits each path (a claim on the path or on a folder around it) without claiming anything.","de":"Sagt, wer jeden Pfad bearbeitet (ein Anspruch auf den Pfad oder auf einen umgebenden Ordner), ohne etwas zu beanspruchen."}}
 ],
 "flags":["--json","--agent","--note","--fixed"],
 "examples":[
  {"command":"repo claim add src/a.ts pkg/ --note=\"rename the parser\"","description":{"en":"Claim a file and a whole folder before editing; refused with the holder's name when another agent edits them.","de":"Beansprucht eine Datei und einen ganzen Ordner vor dem Bearbeiten; mit dem Namen des Halters abgelehnt, wenn ein anderer Agent sie bearbeitet."}},
  {"command":"repo claim who src/a.ts","description":{"en":"See who edits a file without claiming it.","de":"Zeigt, wer eine Datei bearbeitet, ohne sie zu beanspruchen."}},
  {"command":"repo claim release --fixed src/a.ts pkg/","description":{"en":"Free the claims once the edit landed.","de":"Gibt die Ansprüche frei, sobald die Änderung gelandet ist."}},
  {"command":"repo claim list --json","description":{"en":"Machine-readable list of every live claim.","de":"Maschinenlesbare Liste jedes aktiven Anspruchs."}}
 ],
 "notes":[
  {"en":"Claims are advisory: nothing is blocked, but repo land and the replica print a warning for every staged or edited path another live agent holds. The agent is --agent, else the agent of the session (agent names allow letters, digits, dot, dash and underscore, at most 40 characters).","de":"Ansprüche sind Hinweise: nichts wird blockiert, aber repo land und die Replik geben für jeden bereitgestellten oder bearbeiteten Pfad, den ein anderer aktiver Agent hält, eine Warnung aus. Der Agent ist --agent, sonst der Agent der Sitzung (Agentennamen erlauben Buchstaben, Ziffern, Punkt, Bindestrich und Unterstrich, höchstens 40 Zeichen)."},
  {"en":"Without a fleet store the claims live in the local folder .cache/f/claims of the checkout; with one, every origin writes only its own claims and reads those of all origins. Clocks of the origins decide the order of near-simultaneous claims.","de":"Ohne Flottenspeicher liegen die Ansprüche im lokalen Ordner .cache/f/claims des Checkouts; mit einem schreibt jeder Origin nur seine eigenen Ansprüche und liest die aller Origins. Die Uhren der Origins entscheiden über die Reihenfolge fast gleichzeitiger Ansprüche."}
 ]}
i=s.index('"name": "--json"');j=s.index('"operations": [',i);k=s.index(']',j)
assert '"claim"' not in s[j:k]
s=s[:k]+', "claim"'+s[k:]
txt=json.dumps(op,indent=2,ensure_ascii=False)
txt="\n".join("    "+l for l in txt.splitlines())
tail="\n    }\n  ]\n}\n"
assert s.endswith(tail),repr(s[-30:])
s=s[:-len(tail)]+"\n    },\n"+txt+"\n  ]\n}\n"
open(p,'w',encoding='utf8').write(s)
d=json.loads(s);print([o['name'] for o in d['operations']][-3:],len(d['flags']))
