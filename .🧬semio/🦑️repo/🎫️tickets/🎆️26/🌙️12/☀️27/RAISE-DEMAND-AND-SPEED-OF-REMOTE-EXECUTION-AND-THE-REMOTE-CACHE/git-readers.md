# 🌿️ Who reads Git on a worker, and what if `.git` is no longer shared

Read from the code, nothing run or changed, 27 December 2026. Part 1 is the native daemon, part 2 (build library) follows from an audit agent.

## 1. The daemon

### The history query: yes, it asks the local `.git`

`🌿️git/📚️committed/🦀️.rs` runs `git log` in the worktree, from the first of `refs/heads/main`, `HEAD` that resolves (`AncestryPolicy.refs`).

| Caller | Purpose | `.git` old but readable | refs shared, objects not | no `.git` |
|---|---|---|---|---|
| `🔄️engine-refresh/📮️publish/🦀️.rs:597-615`: a put without a base on a path another machine deleted | keep a stale checkout from bringing deleted files back | journal is asked first; Git only for what the journal does not know. Small gap | `error`: put is held | journal only, then published |
| same file, 616-690: any other put without a base | keep a stale checkout from overwriting newer work | **wrong and silent:** the tip resolves, so the answer counts as complete. A version committed after the cut is "unknown" and is published | `error`: put is held and retried, nothing gets out | published unchecked |
| `AncestryPolicy` (incoming puts without a matching base, last 256 commits) | hold a committed ancestor | same gap for commits after the cut | not checked | not checked |

So objects and refs must stop together, and the second gate must change in the same build.

**What it can use instead: the journal.** Every version committed after the cut was a file in the shared tree first, so the journal carries it. The first gate already asks it (`history::path_contents`) before Git. The second should do the same: known in the journal **or** in the local `.git`. The old `.git` answers for the time before the cut, the journal for the time after. Neither new objects nor an answer from the hub are needed.

Limits: the nightly compaction removes the hub's own journal segments older than 14 days, so a hub version from after the cut is forgotten then; and a machine that joins later with a fresh clone has a newer `.git`, which only helps. To close the 14 days: the hub writes the blob ids per path of new commits as one small file into the store. Not needed at first; decide by how often the gate answers "known" from Git alone.

### The rest of the daemon

| Where | Reads | Without shared Git |
|---|---|---|
| `🏃️daemon/🌿️git-glue/🦀️.rs` `watch` (heal, shallow, loose drain) | HEAD, objects | stops by itself: it returns when the manifest holds no `.git/HEAD` |
| same, `publish` and `apply`; `🌿️git/📮️stage/🦀️.rs` | index, tree objects of the base | the stage register `.cache/f/index` needs the archivist's tree objects. It must end with the objects, else workers wait for objects that never come. No live row and no event in the last 24 h; last deletion 20 December |
| `🌿️git/🔱️linearize` | commits | only where commits are made |
| `🌿️git/🛡️guards` | index, ignore rules, attributes of indexed files | index and ignore rules: no effect |
| attestation `head`, `indexTree` | HEAD | already `null` on all 18 machines |

## 2. Is there a switch in today's binary?

**No.** The allow-list (`🚧️boundary/🛂️policy/🦀️.rs:78-90`) is code; its one setting, `GitPolicy.privateRefs`, covers only refs and is compiled in (`include_str!`). None of the `SEMIO_…` variables in the daemon or the boundary concerns it. `.gitignore` is not asked for paths below `.git`. The pack rule (`pack_local`) covers only pack files.

## 3. Build library, clients and Git module

From an audit by a read-only agent (60 places); the rows below I checked in the code myself unless marked (agent). "On workers" means: a session working on that machine calls it, or a service runs it.

**The index matters as much as HEAD.** On a worker only the shared stage (`.cache/f/index`) moves the index. But that register has not moved since 20 December 22:03 (one event in all journals still kept), while the hub committed on 25, 26 and 27 December. So the workers' indexes are most likely a week old already (inferred; `.git` is not readable over the mesh). Ending the register changes nothing for them.

| Reads | Where | With old `.git` | Instead |
|---|---|---|---|
| `diff HEAD` as default base | `🏗️build/🧭️selection/🟦️.ts:49-53`, `repo affected` | selects everything changed since the cut: more and more, slower, nothing missed. Error if HEAD's objects are missing | `--files=…`, `--base=…`; better a default from the change journal |
| index only, `--cached` | `⚡️caching/🚀️bootstrap/📥️admission:54`, `🕸️graph/🔏️seal/📥️membership:25` | none: both add the untracked, not ignored files | – |
| index file modes | `🔍️discovery/✅️owned-file-approvals:140` | files newer than the index get the platform's default mode | – |
| index, gitlinks | `🔍️discovery/📇️registry-catalog-inputs:91` | only a new submodule would be missed | – |
| index holds one file | `🔬️test-file/🧰️needs:78-88` | none; its own text says workers carry no index | – |
| `ls-files -z` for folders to clone | `🚉️land/🎭️stage-run/🐑️clone:34` | not judged; stage runs are on the hub so far | – |
| `git log` for the last author | `🏡️resident/…/🔕️quiet/🟨️.mjs:153` | old or no author in a message; the code expects that | – |
| `git log` to warm the disk cache | `🛰️sidecar/🧱️held-puts:51` | warms old history; only the cache role, on the hub | – |
| `--cached --others --exclude-standard`, `check-ignore` | about 20 places (agent) | none | – |
| `status`, `diff --cached` | `🌿️git/🔭️observe`, worker view, `repo replica verify` | staged and unstaged labels wrong | drop the labels on workers |
| history: `log`, `blame`, `show`, `merge-base` | line counts, metrics, ticket lookup, quarantine, query cache (agent) | old numbers or an error; commands for people | run them on the hub |

No service on a worker needs current Git objects to do its work, apart from the daemon's replay gate in part 1.

## 4. Result

Ending the sharing needs, in one build: allow-list empty; stage register ended; replay gate asks the journal too. Beside it, in TypeScript: `repo affected` with a default base that does not rest on HEAD.
