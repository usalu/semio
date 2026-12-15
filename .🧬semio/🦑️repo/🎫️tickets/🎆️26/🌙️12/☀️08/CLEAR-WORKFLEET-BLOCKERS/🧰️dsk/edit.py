import sys
M="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/"
def sub(path,pairs):
    s=open(path,encoding="utf8").read()
    for a,b in pairs:
        assert s.count(a)==1,(a[:70],s.count(a))
        s=s.replace(a,b)
    open(path,"w",encoding="utf8").write(s)
sub(M+"🧬️schema/🔣️.json",[
 ('"imageFloorBytes": 17287340032,','"reclaimTriggerMarginBytes": 4294967296,\n     "reclaimTargetMarginBytes": 8589934592,\n     "cacheLedger": ["🧰️framework", "🛍️products", "🦑️repo", "🔨️modules", "📚️library", "⚡️caching", "💾️storage", "🧾️ledger", "🔣️policy.json"],'),
 ('"above-image-floor",','"above-reclaim-trigger",'),
 ('free space {free} below the hard floor {floor}.','free space {free} below the reclaim trigger {floor} (the hard floor plus its margin).'),
 ('freier Platz {free} unter der harten Untergrenze {floor}.','freier Platz {free} unter der Rückgewinnungsschwelle {floor} (harte Untergrenze plus Spielraum).'),
 ('''    "reached": {
     "type": "boolean"
    },''','''    "reached": {
     "type": "boolean"
    },
    "cancelled": {
     "type": "boolean",
     "description": "EN: Present (true) when the collect ended early because a cancel was requested or the budget was spent. DE: Vorhanden (true), wenn collect vorzeitig endete."
    },'''),
])
