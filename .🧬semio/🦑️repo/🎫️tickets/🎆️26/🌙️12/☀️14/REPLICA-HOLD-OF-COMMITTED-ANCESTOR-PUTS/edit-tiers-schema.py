#!/usr/bin/env python3
"""🧬️ Adds AncestryPolicy, AncestryCase and GitBlobCase to the tiers schema of the shared worktree (one-shot edit of the ticket, re-run safe: refuses when already applied)."""
import json,os,sys
ROOT=os.path.abspath(os.path.join(os.path.dirname(__file__),*[".."]*7))
PATH=os.path.join(ROOT,"🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🎣️tiers","🧬️schema","🔣️.json")
text=open(PATH,encoding="utf8").read()
if '"AncestryPolicy"' in text: sys.exit("already applied")

def once(old,new):
    global text
    if text.count(old)!=1: sys.exit("anchor not unique: "+old[:60])
    text=text.replace(old,new)

once('    "absentHeads",\n','    "absentHeads",\n    "ancestorPuts",\n')
once('    "eventSources",\n','    "eventSources",\n    "gitBlobs",\n')
ring='''    "ringVerdicts": {
     "type": "array",
     "items": {
      "$ref": "#/definitions/RingCase"
     }
    },
'''
once(ring,ring+'''    "ancestorPuts": {
     "type": "array",
     "items": {
      "$ref": "#/definitions/AncestryCase"
     }
    },
    "gitBlobs": {
     "type": "array",
     "items": {
      "$ref": "#/definitions/GitBlobCase"
     }
    },
''')
once('  "ReleaseCase": {','''  "AncestryPolicy": {
   "description": "EN: the committed-ancestry guard of a replica: when `enabled`, an incoming put whose base is not the content this replica holds is compared with the git blobs its path held in the newest `maxCommits` commits reachable from the first of `refs` that resolves (the archivist line); a put that republishes such a committed ancestor over other content is held (event `held-ancestor`, a `held-ancestor` row in `.cache/f/held-stale.jsonl`), the file is kept and republished on top. The history of a path is read only for such a put and is cached for at most `paths` paths until the resolved commit moves. DE: der Wächter der festgeschriebenen Vorfahren einer Replik: wenn `enabled`, wird ein eingehender Put, dessen Basis nicht der Inhalt dieser Replik ist, mit den Git-Blobs verglichen, die sein Pfad in den neuesten `maxCommits` Commits hielt, erreichbar von der ersten auflösbaren Referenz aus `refs` (der Archivar-Linie); ein Put, der einen solchen festgeschriebenen Vorfahren über anderen Inhalt veröffentlicht, wird gehalten (Ereignis `held-ancestor`, eine Zeile `held-ancestor` in `.cache/f/held-stale.jsonl`), die Datei bleibt und wird darauf neu veröffentlicht. Die Geschichte eines Pfads wird nur für einen solchen Put gelesen und für höchstens `paths` Pfade zwischengespeichert, bis sich der aufgelöste Commit bewegt.",
   "const": {
    "enabled": true,
    "maxCommits": 256,
    "paths": 4096,
    "refs": ["refs/heads/main", "HEAD"]
   }
  },
  "AncestryCase": {
   "description": "EN: the verdict on one incoming put against the committed history of its path: `head` the content the replica holds, `sha256` the content of the put, `base` the content it was written on as far as the replica traces it (null without), `blob` the git blob id of the put, `ancestors` the git blob ids the path held in the scanned commits, `reassert` the explicit restore marker of a user. hold: the put is not the head, its base is not the head, its blob is a committed ancestor and it is no reassert; apply: anything else. DE: das Urteil über einen eingehenden Put gegen die festgeschriebene Geschichte seines Pfads: `head` der Inhalt der Replik, `sha256` der Inhalt des Puts, `base` der Inhalt, auf dem er geschrieben wurde, soweit die Replik ihn zurückverfolgt (null ohne), `blob` die Git-Blob-Kennung des Puts, `ancestors` die Git-Blob-Kennungen des Pfads in den durchsuchten Commits, `reassert` der ausdrückliche Wiederherstellungsmarker eines Benutzers. hold: der Put ist nicht der Stand, seine Basis ist nicht der Stand, sein Blob ist ein festgeschriebener Vorfahre und er ist keine Wiederherstellung; apply: alles andere.",
   "type": "object",
   "additionalProperties": false,
   "required": ["ancestors", "base", "blob", "head", "name", "reassert", "sha256", "verdict"],
   "properties": {
    "name": {"type": "string"},
    "head": {"type": "string"},
    "sha256": {"type": "string"},
    "base": {"anyOf": [{"type": "null"}, {"type": "string"}]},
    "blob": {"type": "string", "pattern": "^[0-9a-f]{40}$"},
    "ancestors": {"type": "array", "items": {"type": "string", "pattern": "^[0-9a-f]{40}$"}},
    "reassert": {"type": "boolean"},
    "verdict": {"enum": ["apply", "hold"]}
   }
  },
  "GitBlobCase": {
   "description": "EN: the git blob id of `text` (its UTF-8 bytes): SHA-1 over `blob <byte length>`, a NUL byte and the bytes, as `git hash-object` names it. DE: die Git-Blob-Kennung von `text` (seine UTF-8-Bytes): SHA-1 über `blob <Bytelänge>`, ein NUL-Byte und die Bytes, wie `git hash-object` sie nennt.",
   "type": "object",
   "additionalProperties": false,
   "required": ["blob", "name", "text"],
   "properties": {
    "name": {"type": "string"},
    "text": {"type": "string"},
    "blob": {"type": "string", "pattern": "^[0-9a-f]{40}$"}
   }
  },
  "ReleaseCase": {''')
json.loads(text)
open(PATH,"w",encoding="utf8").write(text)
print("applied")
