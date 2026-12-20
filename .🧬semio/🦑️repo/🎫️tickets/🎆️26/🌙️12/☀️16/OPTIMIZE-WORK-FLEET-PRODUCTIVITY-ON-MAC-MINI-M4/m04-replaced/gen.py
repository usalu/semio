exec(open('hist.py').read())
import datetime,subprocess
T=lambda h:datetime.datetime.fromtimestamp(int(h.split('-')[0])/1000).strftime('%H:%M')
def short(p):
    parts=p.split('/');return '/'.join(parts[-3:]) if len(parts)>3 else p
def esc(s):return s.replace('|','\\|')
ov={
2:('superseded','m04 added completion slots (07:17); m11 rewrote the same class at 15:03 with a different design (delivered flag, BROWSER_ACTOR_OPERATION_COMPLETIONS_MAXIMUM, which m04 exports in row 28). Head imports match.','none'),
5:('m04 newer','adds optional actionId; consumed by row 4 test (task.actionId) and row 22 dispatch.','none'),
6:('superseded','m04 pendingStaging change kept in head; server/m17/m03/m18 edited on top with base = m04 content.','none'),
22:('superseded','all 50 m04-introduced lines are in head; m11 later added COMMAND_INGRESS_CAPACITY_FAULT branch on m04 base.','none'),
25:('superseded','m04 snapshot_interaction_topology kept; m16 added 13 lines on top (base = m04 sha).','none'),
26:('superseded','same as row 25 (m16 on m04 base).','none'),
27:('superseded','same as row 25 (m16 on m04 base).','none'),
29:('superseded','m04 dropped `commit_witness: false`; m11 churned the file (d344e653, 767c43b1) and put cedade24 = prev bytes back at 15:03 on m04 base chain. Current = later decision.','none'),
36:('m04 newer','Button in ui-react declares `icon: ControlIcon` as required (Button/component.tsx); prev (git a4148354) lacks it, m04 adds icon="x"/"rotate-ccw".','none'),
37:('superseded','m04 operationCompletion schema kept; m14 added 45 lines on top (base chain).','none'),
38:('m04 newer','m04 removed two #[cfg(test)] mods and moved them into 🧪️rotate-fixtures.rs ([[test]] rotate-selection-fixtures in row 45 Cargo.toml; both fixture dirs exist).','none'),
40:('m04 newer','test rewritten to match source javascriptDependencyProviderStateV1/refuse...(…,state) which exist; two assertions of prev (readyProviderFaultV1 round trip, values.from) dropped, the former is covered by ready/tests/provider-missing. Not a proven loss.','none'),
42:('m04 newer','m04 added the mod at 11:03 (prev), then moved the include into the new mutation-unit-tests crate (rows 15, 27, 28: 🔬️unit 🦀️.rs line 14 includes the same 🧬️mutation.rs) at 11:39. Keeping the mod would compile the file twice. NOTE: this machine (g1-server) holds the stale prev bytes 4edb068a (mtime 11:05), fleet head is de315f5d.','none; not written (disk is not m04 bytes, no proven loss); divergence listed in section Findings'),
44:('m04 newer','server put the same content (37cd38da) on 12-20 16:13 over base de439ae5 (accepted).','none'),
45:('m04 newer','server put the same content on 16:13; [[test]] rotate-selection-fixtures matches 🧪️rotate-fixtures.rs (row 8 of new).','none'),
52:('m04 newer','13:29 put after m03 11:48; landMissingJsonFilesV1 + new landJsonReachV1 are both imported by 🔬️gates (lines 4, 390). Residual: 🧪️tests/🟦️.ts:249-256 and 🧾️json-reach/🧪️tests/🟦️.test.ts still call landJsonReachV1 with the old meaning (test follow-up, not a bytes loss).','none'),
55:('superseded','m04 first put 6c5fb285 was the base of m07 edit (older); m07 put ca1117ba (08:12 chain) which m04 re-put; head/disk ca1117ba holds the async tests and bun:sqlite import. Healed.','none'),
}
rows=[];cnt={}
n=0
for x in D:
    if x['kind']!='replaced':continue
    n+=1
    es=ev[x['path']];first=[e for e in es if e[2]==x['m04'][:8] and e[1]=='put' and 'g1-m04' in e[4] and e[0][0]>=1797747000000][0]
    if n in ov: v,e,a=ov[n]
    else:
        pre='m04 own put' if x['prevhlc'].endswith('g1-m04') else x['prevhlc'].split('-',2)[2]
        v='m04 newer'
        e=f"prev {pre} {T(x['prevhlc'])}; m04 put {T(first[4])}; edit builds on prev, no earlier content re-asserted (m04 sha not in earlier journal); disk={'head' if x['disk']==x['head'] else 'other'}."
        a='none'
    cnt[v]=cnt.get(v,0)+1
    rows.append(f"| R{n} | `{esc(short(x['path']))}` | {v} | {esc(e)} | {esc(a)} |")
new=[]
n=0
for x in D:
    if x['kind']!='new':continue
    n+=1
    es=ev[x['path']]
    note=x['path'].endswith(('.md','.sh'))
    e=f"first event ever {T(es[0][4])} today by m04 ({len(es)} put{'s' if len(es)>1 else ''}), not in 03:31 snapshot, journals or git history, no delete event; head=m04, disk=head."
    if not note: e+=' Referenced by workspace/Cargo/path include or discovered test file.'
    cnt['m04 newer (new file)']=cnt.get('m04 newer (new file)',0)+1
    new.append(f"| N{n} | `{esc(short(x['path']))}` | m04 newer (new file) | {e} | none |")
hdr="| id | path (last 3 segments) | verdict | evidence | action |\n|---|---|---|---|---|\n"
md=f"""# g1-m04 base-null republish: replaced and new paths (2026-12-20)

Source: `damage2.json` (166 entries), journals and blobs of the store, git history (read only). Scripts: `m04-replaced/hist.py`, `m04-replaced/gen.py`.

## Verdict counts
{chr(10).join(f'- {k}: {v}' for k,v in cnt.items())}
- undecidable: 0
- regressions proven and still current in the fleet head: 0 (row R42 was the only candidate; disproved, see below)
- files restored: 0; files removed: 0

## Method
1. Replaced: compared prev, m04 first put, head and disk contents line by line; checked whether m04 sha equals an earlier sha of the path (only R42 and R55 did); checked whether lines added by prev edit survive (they were all rewritten by m04 on top, never dropped); checked importers/signatures against the current tree (Button `icon` required, `erasableSyntaxOnly: true` in tsconfig.json makes prev parameter properties invalid in R8, R34, R50, R53, R54, useModeWindows has no utilityRegisterCell, settleOperation(handle, completion), ready/ tests, workspace members).
2. New: none of the 111 exists in git HEAD or history, in the 03:31 snapshot or in any journal before m04's put; all first events fall in 07:17-14:51 today. So none is a long-deleted or moved file, hence nothing to remove.
3. Restores: a restore needs a proven older m04 content that is still the head and a disk that still has exactly m04's bytes. None qualified.

## Findings (not edits)
- R42 (`retained-clone/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`): looks like a regression by sha (m04 re-put the base de315f5d of its own 11:03 edit) but is a deliberate move of the include into the new `mutation-unit-tests` crate. g1-server disk still has 4edb068a (replica held the put); if the server later publishes it, the file is compiled twice. Left alone; the server's replica should adopt de315f5d.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/Cargo.lock` is not in the damage list, but the head (g1-m18 blind put 15:38, 40baca56) has no rows for `semio-s-artifact-puzzle-2d-retained-engine` and `...mutation-unit-tests`, which the workspace Cargo.toml (lines 33-34) and m04's note in R36 expect. Unverified whether cargo regenerates them; not part of this task.
- R2 and R29: later puts by g1-m11 were also blind (base none) at 15:03; their current content is consistent with importers, but m11's blind puts were not audited here.

## Replaced (55)
{hdr}{chr(10).join(rows)}

## New (111)
{hdr}{chr(10).join(new)}
"""
open('../m04-replaced-paths.md','w').write(md)
print(cnt)
