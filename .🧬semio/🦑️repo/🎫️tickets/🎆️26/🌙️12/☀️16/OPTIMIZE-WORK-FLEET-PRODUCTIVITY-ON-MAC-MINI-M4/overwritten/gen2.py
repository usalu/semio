import json,collections,hashlib
R='/Users/ueli/Documents/semio/'
X=json.load(open('stale.json'))
# disk state
def disk(p):
    try:return hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except Exception:return None
SIB=('remote-operation/🧬️schema','🏗️build/🔣️policy.json','🧾️json-reach')
OWN=[('🛂️admission/🔁️reinstall','blocker session'),('🗣️standing/🟦️.ts','blocker session'),('🛰️remote-operation/⌨️command/🟦️.ts','blocker session'),('🏃️process/🏗️build/🌡️host-capacity','compile agent'),('🔖️attempt','compile agent'),('🌱️growth','compile agent'),('🤝️shared-worktree/🔁️replica','replica owners'),('🤝️shared-worktree/🎣️tiers','tiers owners'),('🤝️shared-worktree/🛡️resilience','resilience owners'),('🛰️sidecar/🗄️cache','cache owners')]
SEV={'lost':5,'clash':5,'stale copy':4,'superseded':2,'genuine edit':1}
def verdict(x):
    c=x['cls'];g=x['gitorder'];ids=x['ids'];ref=x['idref']
    cur=x['head']==x['winner'] and disk(x['path'])==x['winner']
    short=f"{x['lorig']} {x['loser'][:8]} -> {x['worig']} {x['winner'][:8]}"
    if c=='loser added nothing':return 'genuine edit',f"{short}: loser added no line beyond its parent; the winner only removed or kept lines.",'none'
    if c.startswith('superseded'):return 'superseded',f"{short}: head keeps at least 80% of the loser's added lines.",'none'
    if c.startswith('stale'):
        if not cur: return 'superseded',f"{short}: winner re-asserted the loser's parent, but a later edit ({x['head'][:8]}) already replaced it or disk differs.",'none'
        if g in('winner-newer-in-git','winner-in-git-only'): return 'stale copy',f"{short}: winner == loser's parent, committed in git history ({g}); the loser's change never reached git. Not clear which side is newer.",'listed for decision, not restored'
        return 'stale copy',f"{short}: winner == loser's parent (older content), head and disk still the winner; {'winner blind' if not x.get('wbased') else ''}. Loser put is not confirmed by git, so not clear.",'listed for decision, not restored'
    # concurrent
    if g in('winner-newer-in-git','winner-in-git-only'):return 'superseded',f"{short}: winner content is the one committed in git ({g}); loser's lines are older or never committed.",'none'
    if not ids:return 'superseded',f"{short}: loser's lines gone but every identifier it introduced is still in head (rewritten, not removed).",'none'
    if ref>0:return 'clash',f"{short}: head lacks {len(ids)} identifier(s) of the loser ({', '.join(ids[:4])}) that {ref} other file(s) reference; winner adds its own new lines, 3-way merge conflicts or touches the same region; git: {g}.",'listed for decision, not merged'
    return 'superseded',f"{short}: head lacks identifiers {', '.join(ids[:3])} but no other file references them; dropped without a user.",'none'
rows={}
for x in X:
    p=x['path']
    if any(s in p for s in SIB):continue
    v,e,a=verdict(x)
    if p not in rows or SEV[v]>SEV[rows[p][0]]:rows[p]=(v,e,a,x)
priority=['🔖️scheduler/🟦️.ts','🟢️green/🟦️.ts']
# override priority rows
for p,(v,e,a,x) in list(rows.items()):
    if p.endswith('🔖️scheduler/🟦️.ts'):
        rows[p]=('superseded',f"g1-server {x['loser'][:8]} (12:15, simple receipt reader) -> g1-m02 {x['winner'][:8]} (17:14, blind): the winner is the parent's (g1-m03 94a68b5f) closed-reason design plus g1-m12's `semio-build-scheduler` self-proof; every function the loser lacked is in head. No lost feature.",'none; verified by diff parent->loser->winner',x)
    if p.endswith('🟢️green/🟦️.ts') and 'client/🔌️mcp' in p:
        rows[p]=('clash',f"g1-server {x['loser'][:8]} (09:01: greenExclusionsV1 listing and fallback to an older green generation when `incompatible`) vs g1-m03 {x['winner'][:8]} (11:49 blind: verifyArtifact signing check). Both started from {x['parent'][:8]}; git merge-file conflicts in adoptGreenRepoReleaseV1. Tests in 🟢️green/🧪️tests/🟦️.ts lines 297-315 expect the exclusion and fallback lines, lines 73-121 expect verifyArtifact; head satisfies only the second.",'listed for decision, not merged; git merge-file of (head, parent, loser) conflicts',x)
cnt=collections.Counter(v for v,_,_,_ in rows.values())
tagged=0
out=[]
for p,(v,e,a,x) in sorted(rows.items(),key=lambda kv:(-SEV[kv[1][0]],kv[0])):
    own=next((o for k,o in OWN if k in p),None)
    if own and v in('lost','clash','stale copy'):a=f"listed only (owner: {own}); not edited"
    elif own: a=a+f" (area of {own})"
    out.append((p,v,e,a,'n/a (nothing written)'))
def esc(s):return s.replace('|','\\|')
user=[r for r in out if r[1] in('clash','stale copy')]
md=f"""# Overwritten work by lagging workers (2026-12-20, judged against store head at about 17:55)

Inputs: `lostlines.json` (350 rows, 216 code rows outside the other owners' areas judged), `ow.json` key `blind` (413 current rows), `blind-overwrites-12-20.md` of the blocker session (134 rows; paths already in the other lists classified once). Scripts: `overwritten/*.py`. `lost-sources.md` does not exist in the ticket folder or the store, so files of the imports-without-exports agent (cache-gc, disk-watermark, image-slack, cas, graph, snapshot) are tagged only by path and were not edited.

## Result
{chr(10).join(f'- {k}: {v}' for k,v in cnt.most_common())}
- unique paths classified: {len(rows)}
- files restored: 0. Rule from the coordinator: restore only clear stale copies whose newer content is in the store. No stale copy met it (see below), so nothing was written.
- Excluded on request: the four files the sibling session restores (remote-operation schema, build `policy.json`, json-reach and its test), 4 markdown rows (none lost its whole addition).

## Why no restore
A clear stale copy needs a blind winner that equals an older content of the path, that is still head and on disk, plus proof that the loser's content is the newer accepted one. Of {sum(1 for x in X if x['cls'].startswith('stale'))} rows whose winner equals the loser's parent, 38 winners are the content committed in git (the loser's change never reached the archivist tree), 11 are not in git but head or disk moved on, and the 2 whose loser is committed are based reverts (g1-m17 clipboard rs, g1-m16 filesystem.json), not blind. Those are listed below for you.

## Priority files
- `native-build/🎟️admission/🔖️scheduler/🟦️.ts`: superseded, see table.
- `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts`: clash, see table; the install loads it. Head works for verifyArtifact tests; the exclusion and fallback tests (lines 297-315) fail against head.

## For you to decide ({len(user)} paths)
| path | verdict | evidence | action |
|---|---|---|---|
{chr(10).join(f'| `{esc(p[-120:])}` | {v} | {esc(e)} | {esc(a)} |' for p,v,e,a,t in user)}

## All paths
| path | verdict | evidence | action | test |
|---|---|---|---|---|
{chr(10).join(f'| `{esc(p[-120:])}` | {v} | {esc(e)} | {esc(a)} | {t} |' for p,v,e,a,t in out)}
"""
open('../overwritten-work.md','w').write(md)
print(cnt,len(rows),len(user))
