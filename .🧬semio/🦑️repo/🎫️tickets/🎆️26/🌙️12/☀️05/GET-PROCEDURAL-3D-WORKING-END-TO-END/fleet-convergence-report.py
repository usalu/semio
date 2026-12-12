import json,datetime,collections
G='🗑️generated/'
d=json.load(open(G+'fleet-convergence-classify.json'))
m={x['path']:x for x in json.load(open(G+'merge-preview.json'))}
t=lambda ms:datetime.datetime.fromtimestamp(ms/1000).strftime('%m-%d %H:%M')
rows=d['rows'];c=[r for r in rows if r['cls']=='c'];ident=[r for r in c if r['sub']=='identical'];diff=[r for r in c if r['sub']=='differs']
mc=collections.Counter((x['trackedAtHead'],x.get('headEqualsStore'),x.get('headEqualsLocal'),x.get('mergeVsHead')) for x in m.values())
o=[]
w=o.append
w('# Fleet convergence of g1-m02: classification, undo assessment, cause, plan\n')
w('Read-only evidence run. Nothing was written to the store or to tracked files. Scripts: `fleet-convergence-classify.ts`, `fleet-convergence-queue2.ts`, `fleet-convergence-merge-preview.py`, `fleet-convergence-history.ts`, `fleet-convergence-report.py`. Lists for the plan: `fleet-convergence-restore-91.list`, `fleet-convergence-merge-34.list`, `fleet-convergence-manual-2.list`, `fleet-convergence-overwrites.list`, `fleet-convergence-overwrites-not-in-backups.list`, `fleet-convergence-after-backup.list`.\n')
w('## 1. Classification of the 439 files (store fold = newest snapshot + journal to the heads)\n')
w('The local register is nearly empty (2,232 puts, 99,311 links, 85,530 deletes), so almost no file has a recorded base. The "base" used here is the store winner at the snapshot cursor plus the Git HEAD blob as a proxy.\n')
w('| class | meaning | count |\n|---|---|---|')
w(f'| (a) | store unchanged or path unknown to store, safe to publish | {sum(1 for r in rows if r["group"]=="list" and r["cls"]=="a")} (237 new local only) |')
w('| (b) | store changed by others since local base, conflict | 0 with a real register base; 34 under the HEAD proxy (below) |')
w(f'| (c) | path new on both sides (no base, store has a version) | {len(c)} ({len(ident)} byte-identical, {len(diff)} differ) |')
w('| (d) | deleted in the store | 0 |')
w('\nThe 439-file list is exactly the 439 non-directory entries of `files-since-0300.tar` (verified; the tar has 878 members because of `._` AppleDouble twins). The list contains 194 paths ignored by `.gitignore` (184 under the repo cache), 193 of them class (a). `files.txt` (370) is a subset-overlap; the 119 extra paths of `files.txt` classify as 118 (a) plus 1 local-missing (`.claude/scheduled_tasks.lock`).\n')
w('### (b) real-base conflicts: none\n')
w('### (d) store deletions: none\n')
w('### (b) under the HEAD proxy: 34 files where HEAD differs from the store and from local (3-way merge via `git merge-file local HEAD store`)\n')
w('| path | store origin | hlc (UTC-local) | store bytes | local bytes | queued | merge vs HEAD |\n|---|---|---|---|---|---|---|')
for x in m.values():
    if x['trackedAtHead'] and not x.get('headEqualsStore'):
        w(f"| `{x['path']}` | {x['storeOrigin']} | {t(int(x['storeHlc'].split('-')[0]))} | {x['storeBytes']} | {x['localBytes']} | {x['queued']} | {x['mergeVsHead']} |")
w('\n### (c) both sides have the path, no base: summary\n')
w('Preview breakdown (tracked, HEAD==store, HEAD==local, merge verdict): '+'; '.join(f'{k}: {v}' for k,v in mc.items())+'\n')
w('91 differing files have HEAD equal to the store version: the local edit is a pure edit on top of the store content, so the local file can be published as a clean successor after the store content is applied and the local diff re-applied (`fleet-convergence-restore-91.list`). 2 files are untracked and need a manual look (`fleet-convergence-manual-2.list`).\n')
w('#### (c) full list\n')
w('| path | sub | store origin | hlc | store bytes | local bytes | local mtime | diffstat |\n|---|---|---|---|---|---|---|---|')
for r in c:
    s=r['store'];x=m.get(r['path'],{})
    w(f"| `{r['path']}` | {r['sub']} | {s['origin']} | {t(int(s['hlc'].split('-')[0]))} | {s['bytes']} | {r['local']['bytes']} | {t(r['local']['mtimeMs'])} | {x.get('diffstat','')} |")
w('\n### (a) 237 new-local-only paths\nListed in `files-since-0300.txt` minus the (c) paths above; no store entry exists. Safe to publish. 7 files changed after the backup tar was taken (`fleet-convergence-after-backup.list`, all cache files).\n')
w('## 2. Undo assessment\n')
w('Running daemon code is snapshot `5f69e6235a8d`, started Dec 10 14:54. A newer snapshot upgrade is `exhausted` (`.cache/f/newer-code.json`: self-check failed, `createBoundedReadV1` not found). Differences between running snapshot and worktree touch only `replica/🟦️.ts` (boot and code sharing), `tiers/🟦️.ts` (`staleContentVerdictV1`, chmod) and `quarantine`; `materialise` and `attest` are byte-identical. Attest publishes `publishCode` 2, floor `minimumPublishCode` 2 (`tiers/🧬️schema/🔣️.json:316`), so the undo is not blocked by the floor.\n')
w('Quoted deciding lines (`replica/🟦️.ts`): fence `return {level:level||truncated,touched,truncated};` (1910); storm gate `if(unknown.length<=stormThreshold)return true; ... takeOverRegistersV1` (1262-1269, threshold 1000); queue skip `else if(replica.queue.has(entry.path))slice.splice(index,1);` (2026); base `base=current?.operation==="put"?current.sha256!:null` (2056); stale-base `staleBaseVerdictV1` (`tiers` 447-448): `return baseHlcMs!==null&&mtimeMs+slackSeconds*1000<baseHlcMs&&mtimeMs+horizonSeconds*1000>=nowMs?"stale":"publish"`.\n')
w('Verdict: after unpark the full scan walks the tree. Paths that the store holds newer and that sit in the 355,945-event queue are skipped by the queue check, so they are not republished. Paths with no queue entry and no register base get `base=null`/store sha as the current store version, and `staleBaseVerdictV1` returns `publish` when the base hlc is null, so the guard does NOT protect them. The 3,436 worktree files that the queue would overwrite are older than the store: inbound apply takes the `olderCopyV1` branch (`materialise` 125-127, 346-351), keeps the local bytes in `.cache/f/lost` (cap 2000 entries, so 1,436+ would be dropped from lost) and installs the store version. `mergeLocal` (144-153) needs a register base, which is absent, so it falls through to `holdBack` (437-438): local kept, published on top, store bytes to lost and the conflict ledger. Worktree held-back count measured by `queue2`: 0; overwrites: 3,436 (3,292 equal HEAD, 144 differ from HEAD, of which 121 are already in the backup lists and 23 are not: `fleet-convergence-overwrites-not-in-backups.list`, 333,520 bytes).\n')
w('## 3. Cause of "HEAD content over the uncommitted tiers file"\n')
w('Segment 114 of g1-m02 holds 52 non-`.git` puts at Dec 10 03:08-03:21; 51 carry exactly the Git HEAD blob sha with `base` set to the previous store sha, while the disk mtimes were Dec 9 (older than the store versions). That is the republish storm of HEAD content over newer store content that the coordinator flagged. The register was empty after the earlier `compacted stage:book`, so the stale-base guard had no base to compare, and the storm check only fires above 1000 unknown paths. The running (older) `staleContentVerdictV1` lacks the `base===predecessor` and ordering conditions that the worktree version has (diff above), so the one-shot quarantine is looser than the current source. The exact tiers-file overwrite event is not retained in the journal (history grep found nothing); no git restore or reset path exists in the tiers module, and `BLOCKED_GIT_VERBS` (`hooks/tool-policy/🦀️.rs:240`) blocks checkout, reset, restore, stash for agents. Whether the current code still does it: the worktree code adds `base===predecessor`, but the loss of the register base is not fixed by it; confidence moderate.\n')
w('## 4. Recommended sequence\n')
w('1. g1-m02 (here, no daemon action): verify the backup tarball (`tar -tf` 439 entries ok) and add the 23 not-in-backup overwrite paths: `tar -cf ~/semio-g1-m02-setup/backup-unpublished-20261211/overwrites-extra.tar -T fleet-convergence-overwrites-not-in-backups.list` (run from the worktree root).')
w('2. g1-server (coordinator): `repo replica retire g1-m02 --undo`.')
w('3. g1-m02: watch `repo replica status` until the queue of 355,945 drains; do not edit the 144 locally different overwrite paths meanwhile.')
w('4. After drain, per class: 237 (a): they publish unchanged. 75 identical (c): nothing to do. 91 HEAD==store (c): apply the local diff from the backup tar onto the new store content and save. 34 proxy-(b): `git merge-file -p local HEAD-blob store-version` (base = `git cat-file blob HEAD:path`); clean ones save, conflicts hand-edit. 2 untracked: manual.')
open('📓️fleet-convergence.md','w').write('\n'.join(o)+'\n')
