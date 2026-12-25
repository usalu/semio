import sys,json,re
S,T=sys.argv[1],sys.argv[2]
def worker(t): return open(f"{S}/{t}.failed.txt").read().split("\n")[:-1]
def bunf(t,k): return sorted(re.sub(r" \[[\d.]+ms\]$","",l.rstrip()[7:].split(" > ")[-1]) for l in open(f"{S}/{t}.{k}.log") if l.startswith("(fail)"))
for n in (worker,lambda t:bunf(t,"settle"),lambda t:bunf(t,"fault")):
    assert n("now")==n("noabc")==n("preseal")
proto="fixtures declare `appChannelVersion` 26, the code is at 27"
lim="bun runs a vitest suite: `vi.advanceTimersByTimeAsync` does not exist there (6/0 under vitest)"
fault={"an owned stale fault does not prevent a later foreign operation from settling":"`consumeTypedOperationEffects` throws at the first owned fault, so the later foreign one is never read",
"accepted stale faults settle their exact operations before a nested call can fail":"`TypedOperationRouter.accept` never settles a fault page",
"an accepted owned stale fault settles its exact waiter once and remains the call fault":"`TypedOperationRouter.accept` never settles a fault page",
"closing a call with a parked fault settles that operation exactly once":"`close` announces a parked fault but never calls `settleFault`"}
def table(rows): return "| Failing law | Cause |\n|---|---|\n"+"".join(f"| {a} | {b} |\n" for a,b in rows)
out="""
## Attribution of the failing suites (in ccx)

Three `cp -Rc` clones of ccx in the scratchpad (`cmp/`), package links pointing into each clone: **now**, **without A3/A12/A4**, **before the earlier seal fixes** (`ccx-seal-fixes-1224.patch` reversed; equals `seal-before/`). The failing names are identical in all three, so all 22 are older (c): none comes from either fix batch. Nothing was fixed. ccx and the patch are unchanged by this step. The one difference in counts is the added folder law, which passes (88/16 with it, 87/16 without).

### `📚️worker-law-suites` (vitest), 16

Checked by setting the code constant back to 26 in the clone: 103/1.

"""
out+=table([(n, "retention limit is now 128 MiB (`2 * EDIT_MAXIMUM_BYTES`); the law still builds about 1 MiB of messages" if n.startswith("bounds retained") else proto) for n in worker("now")])
out+="\n### `operation-settle`, 2\n\n"+table([(n,lim) for n in bunf("now","settle")])
out+="\n### `fault-notices`, 4\n\nReal gaps between the laws and `📬️typed-result`; a stale fault can leave its input waiting. Left for the next version.\n\n"+table([(n,fault[n]) for n in bunf("now","fault")])
open(T+"/seal-a3-a4-a12-1224.md","a").write(out)
print(out[:200]); print(len(worker("now")),len(bunf("now","settle")),len(bunf("now","fault")))
