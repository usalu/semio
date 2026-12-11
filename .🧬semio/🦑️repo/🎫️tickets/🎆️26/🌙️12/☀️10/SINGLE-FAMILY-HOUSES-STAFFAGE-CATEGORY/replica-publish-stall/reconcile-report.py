import pickle,sqlite3,datetime,os,hashlib,collections
G='🗑️generated/'
db=sqlite3.connect('file:/private/tmp/claude-501/s/608184944292/scratchpad/stale-sentinel/idx.sqlite?mode=ro',uri=True)
t=lambda m:datetime.datetime.fromtimestamp(m/1000).strftime('%d.%m %H:%M:%S')
R='/Users/ueli/Documents/semio/'
def sha(p):
    try:return hashlib.sha256(open(R+p,'rb').read()).hexdigest()
    except Exception:return None
s=lambda h:(h or '-')[:8]
g1=pickle.load(open(G+'g1b.pkl','rb'));g1x=pickle.load(open(G+'g1.pkl','rb'))
_,g2=pickle.load(open(G+'enum-12:00.pkl','rb'))
g2a={r['path']:r for r in pickle.load(open(G+'g2.pkl','rb'))}
g2b={r['path']:r for r in pickle.load(open(G+'g2b.pkl','rb'))}
g3=pickle.load(open(G+'g3r.pkl','rb'))
o=[]
o.append('# Stale Revert Reconciliation (10.12.2026, run 23:35 to 00:20)\n')
o.append('Scope: three groups left over by the lineage restores (`replica-publish-stall/reports/stale-revert-sentinel.md`, `reports/replica-publish-stall.md`). Scripts: `replica-publish-stall/reconcile-*.py` (read-only on the store and the journal index; restores only through create-tmp, re-check sha, rename). The event index is the sentinel\'s `idx.sqlite`; blobs are `/Volumes/semio-store/v1/blobs`. All times are local, `DD.MM HH:MM:SS` when the day matters.\n')
o.append('Key finding for groups 1 and 2: the sentinel picks its target `T` as the newest descendant by first-put base pointers. Machines with a skewed clock (g1-m18, g1-m14, g1-m15) published versions whose hlc is older than the version they derive from, and g1-server kept re-putting the older content for hours afterwards, so the fleet deliberately converged on it and the blob of `T` was dropped. Where the last put of a non-stale origin equals the local file, the file is not stale.\n')
o.append('Side fix: `repo` itself was broken by a stale revert not in any group: `📦️budget/📐️elastic/🟦️.ts` held `431ac4ac` (g1-m11 blind put 18:55:11) and lacked the export `imageGrowCapBytesV1`, so every `repo` command failed with `SyntaxError: export not found`. It is the 34th file of group 1 (its `T` blob `eafa4790` is missing), recovered below. At the end `repo capacity run` fails for another reason that is not a stale revert: `📦️budget/🔣️policy.json` was edited by another agent at 23:57:26 and no longer validates against its schema ("Closed repository cache partition declaration required"); the tar-index scan therefore ran as plain `python3 -I` (read only, 130 MB index).\n')
# group 1
o.append('## Group 1: 34 files whose newer blob is missing from the store\n')
o.append('Sources searched for every path: store blobs (T and all descendants), 210 `bootstrap/code/*/files` snapshots, the 07:57 worktree tar via its `.entries` index (the tar was not extracted: its sha equals the local file in all cases), `⚡️cache/implementation` copies, `.cache/b/r/m/u/sealed/*` (framework paths), `git cat-file HEAD:path` (read only). `T` = target of the sentinel.\n')
o.append('Counts: 1 recovered and restored, 32 not stale (server re-put the local content after `T`), 1 ambiguous ping-pong. Nothing newer than local exists in any source for the 33 remaining.\n')
o.append('| path | verdict | action | evidence |\n|---|---|---|---|')
elastic='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts'
o.append('| `%s` | stale revert, recovered | restored `768a3913` from code snapshot `0826ee08` (also in 4 others), sha256 verified; local was `431ac4ac` | `431ac4ac` was put by g1-m11 at 10.12 18:55:11, blind; g1-server held `768a3913` (puts 10.12 01:26, 15:44, 16:26:13), g1-m12/m18 put `431ac4ac` at 02:20/02:52 and g1-server reverted it at 02:29/02:52 (base `431ac4ac`). Sentinel `T` `eafa4790` (g1-m10/m18 lineage) has no blob and no copy anywhere, but is not newer than the 16:26 server version; the file also fixes the `repo` crash. g1-m03 republished `768a3913` at 23:35:19 (base `431ac4ac`). |'%elastic)
for x,b in zip(g1x,g1):
    p=x['path'];i=b['i']
    cs=', '.join('%s x%d'%(h[:8],len(v)) for h,v in x['cands'].items())
    if b['lg_is_C']:
        extra=''
        if i==0:extra=' Store blob `3ed0072a` (09.12 21:51, descendant of `C` by base) and tar `6691efa8` (10.12 05:29) are older than the later re-puts.'
        if i in(7,9):extra=' `git HEAD` holds a pre-history blob (`%s`) that is not in the journal: not provably a descendant, not used.'%list(x['cands'].keys())[0][:8] if False else ' The only other copy is `git HEAD:path`, a blob that is not in the journal (older history), not provably a descendant.'
        if i==27:extra=' Code snapshots hold other shas (`00268e5a`, `88852dfc`, `acb05c1e`) not in the journal: no proof they descend from `C`.'
        if i==32:extra=' Code snapshots hold only ancestors of `C` (`bdf92e19`, `3115b391`, `90e71900`, `8a0daa84`, `999a8aad`). Lost: m15 versions `6089e7d2`, `0dae89c3`, `772477bc`, `954d03dc` (09.12 22:54 to 10.12 01:35).'
        ev='local == `C` `%s` (g1-m11 put %s %s, same content as the server\'s). g1-server re-put `C` %d times after `T` until %s; tar 07:57 %s. `T` `%s` first put %s by %s (C first %s); `T` blob is in no source%s.%s'%(s(b['C']),b['E'][1][-3:],b['E'][0],b['n_c_after_T'],b['lgt'],'holds `C`' if b['tar']=='C' else 'holds %s'%b['tar'],s(b['T']),b['Tfirst'],x['Tt'][3][-3:],b['Cfirst'],' (candidates: %s)'%cs if cs else '',extra)
        o.append('| `%s` | not stale (false positive) | none | %s |'%(p,ev))
    else:
        o.append('| `%s` | ambiguous ping-pong | none (left) | server put `c994fe79` blind 10.12 06:54, g1-m10 put `bc9cd76b` (local) with base `c994fe79` at 07:09, server put `c994fe79` again 07:17 and at 12:24, 15:55, 16:26:14; g1-m11 re-put `bc9cd76b` blind at 19:08:07. `c994fe79` is not derived from `bc9cd76b` and `T` `8bfd6021` has no blob. Blob `c994fe79` exists in the store but a deliberate g1-m10 edit cannot be excluded. Not in the tar. |'%p)
o.append('')
# group 2
o.append('## Group 2: files whose bytes differ from the stale put\n')
cnt=collections.Counter()
rows=[]
for p,a in g2a.items():
    b=g2b[p];L=sha(p)
    now='restored' if b['status']=='restored' else ''
    cls=b['cls']
    legit=b['legit']
    if now:
        v='partial revert / stale variant' if cls=='older-ancestor' else 'other stale variant'
        v='stale: local held an older known version (%s of the newest)'%('ancestor' if cls=='older-ancestor' else 'sibling, not on the newest lineage')
        act='restored `%s` (store blob, sha256 verified; local was `%s`, known journal version, so no local edit lost)'%(s(legit[3]),s(b['L']))
        cnt['restored']+=1
    elif a['cls']=='already-newest' and b['cls']=='equals-newest':
        v='already newest: local == `T` == last non-stale put';act='none';cnt['newest']+=1
    elif a['cls']=='already-newest':
        v='already newest lineage leaf `T`; a later g1-server blind re-put of an ancestor exists (fleet disagrees, local keeps the descendant)';act='none';cnt['newest-leaf']+=1
    else:
        v='real edit since: local == last legitimate version (%s %s)'%(legit[2][-3:],t(legit[1]));act='none';cnt['real']+=1
    ev='local `%s`, stale `C` `%s`, sentinel `T` `%s`, last non-stale put `%s` by %s %s'%(s(L),s(a['C']),s(a['T']),s(legit[3]),legit[2][-3:],t(legit[1]))
    rows.append((p,v,act,ev))
o.append('Re-derived at 00:20 with the sentinel\'s own selection (since 12:00): %d paths now differ from the stale put (the earlier count of 157 was a subset at 23:29; the sentinel and the daemon changed the rest since). Unknown-content files (bytes in no journal version): 0, so there is no unrecorded real edit and no mechanical partial revert (a mix of `C` and `T` hunks with no foreign line was tested, none found). Result: %s.\n'%(len(rows),dict(cnt)))
o.append('| path | verdict | action | evidence |\n|---|---|---|---|')
for r in sorted(rows,key=lambda r:(r[2]=='none',r[0])):o.append('| `%s` | %s | %s | %s |'%r)
o.append('')
# group 3
o.append('## Group 3: 47 g1-m03 puts of 10.12 17:55:58 to 17:57:00 derived from a base older than the newest peer version\n')
c3=collections.Counter(x['action'] for x in g3)
o.append('Selection: every g1-m03 put in the window whose base is not the then-current version and whose sha is not the current version (47 of 161 puts with history). `M` = the g1-m03 put, `B` = its base, `P` = newest peer version at that moment (all g1-server, 16:17 to 16:58). Local `L` is compared to `P`, `M` and later edits; a 3-way merge (`git merge-file -p L B P` on temp files, no repo change) tells whether `L` contains the peer change. Actions: %s. "merge" rows are fork cases where both sides edited and a clean 3-way merge exists: not applied, because both sides are real work and the Rust build cannot validate a merge.\n'%dict(c3))
o.append('| path | verdict | action | evidence |\n|---|---|---|---|')
for x in sorted(g3,key=lambda x:(x['action']=='none',x['path'])):
    act={'none':'none','restore-P':'restored `%s` (newest peer version)'%'P','merge':'not applied: clean 3-way merge of `P` into local exists','manual':'not applied: conflicting hunks, owner must merge','manual-clean':'not applied: clean merge exists, local has later edits'}[x['action']]
    if x['action']=='restore-P':act='restore `%s` %s'%(s(x['P']),'applied' if x.get('status')=='applied' else x.get('status',''))
    later=', later: '+'; '.join('%s %s %s'%(a[0][-3:],a[1],s(a[2])) for a in x['later'][:3]) if x['later'] else ''
    o.append('| `%s` | %s | %s | `M` `%s` (base `%s`, put %s), `P` `%s` (%s %s), local `%s`%s |'%(x['path'],x['verdict'],act,s(x['M']),s(x['B']),x['mput'],s(x['P']),x['fP'][0][-3:] if x['fP'] else '',x['fP'][1] if x['fP'] else '',s(x['L']) if x['L'] else '-',later))
open('reports/stale-revert-reconciliation.md','w').write('\n'.join(o)+'\n')
print(cnt,c3,len(o))
