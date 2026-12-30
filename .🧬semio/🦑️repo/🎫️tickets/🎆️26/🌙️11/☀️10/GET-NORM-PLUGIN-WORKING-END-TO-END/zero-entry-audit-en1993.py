"""🕳️ Zero test on the EN 1993 oracle: sets every number other than 0 of the committed outcome documents to 0, one at a time, and lists rows that improve, become not applicable or vanish. Usage: `python -B zero-entry-audit-en1993.py <subset folder> <result.json> [largest number of trials per field over all documents]`; adapted from `zero-entry-audit-en1998.py`, reads only."""
import collections, copy, glob, importlib.util, json, signal, sys, time

S, OUT = sys.argv[1:3]
LIMIT = int(sys.argv[3]) if len(sys.argv) > 3 else 10**9
spec = importlib.util.spec_from_file_location("live", S + "/🔮️oracles/🚦️check-outcome/🐍️.py")
m = importlib.util.module_from_spec(spec); sys.modules["live"] = m; spec.loader.exec_module(m)
RANK = {"fail": 3, "unverifiedBasis": 2, "warning": 1, "pass": 0, "info": 0, "notApplicable": 0}


class Slow(Exception):
    pass


def late(*_):
    raise Slow()


def rows(d):
    r = m.evaluate(d)
    r = r["checks"] if isinstance(r, dict) else r
    return {c["id"]: (c.get("status") or ("fail" if c["utilization"] > 1 else "pass"), c["utilization"]) for c in r}


def leaves(o, p=()):
    if isinstance(o, dict):
        for k, v in o.items(): yield from leaves(v, p + (k,))
    elif isinstance(o, list):
        for i, v in enumerate(o): yield from leaves(v, p + (i,))
    elif isinstance(o, (int, float)) and not isinstance(o, bool) and o != 0: yield p


def save():
    with open(OUT, "w", encoding="utf-8") as f: json.dump([[*k, *v] for k, v in sorted(found.items())], f, ensure_ascii=False)


signal.signal(signal.SIGALRM, late)
docs = sorted(glob.glob(S + "/🧪️tests/🧫️fixtures/📄️oracle-documents/*/🔣️.json") + glob.glob(S + "/🧪️tests/🧫️fixtures/🎪️showcase/**/*.json", recursive=True))
found, crash, used, total, start = collections.defaultdict(lambda: [0, None, 0]), collections.Counter(), 0, collections.Counter(), time.time()
for path in docs:
    d = json.load(open(path, encoding="utf-8"))
    if "members" not in d: continue
    used += 1
    save()
    base = rows(d)
    print(used, path.split('/')[-2], round(time.time() - start), 's', flush=True)
    ids = {str(e.get("id")) for t in d.values() if isinstance(t, list) for e in t if isinstance(e, dict)}
    gen = lambda k: ".".join("*" if any(q in ids for q in (seg, *seg.split("-"))) else seg for seg in k.split("."))
    count = collections.Counter()
    for p in leaves(d):
        field = ".".join("[]" if isinstance(q, int) else str(q) for q in p)
        count[field] += 1
        if count[field] > 2 or total[field] >= LIMIT: continue
        total[field] += 1
        g = copy.deepcopy(d); o = g
        for q in p[:-1]: o = o[q]
        o[p[-1]] = 0 if isinstance(o[p[-1]], int) else 0.0
        signal.alarm(5)
        try: now = rows(g)
        except Slow: crash[(field, "slow")] += 1; continue
        except Exception as e: crash[(field, type(e).__name__)] += 1; continue
        finally: signal.alarm(0)
        noted = any(k in base and (RANK[v[0]] > RANK[base[k][0]] or v[1] > base[k][1] + 1e-9) for k, v in now.items()) or any(k not in base and RANK[v[0]] >= 2 for k, v in now.items())
        for k, (st, u) in base.items():
            if k not in now: kind, new = "vanishes", None
            else:
                st2, u2 = now[k]
                if st2 == "notApplicable" != st: kind = "notApplicable"
                elif st2 != "fail" and u2 < u - 1e-9: kind = "zero" if u2 == 0 else "better"
                elif st2 == "fail" and u2 >= 1e6 and u2 > u + 1e-9: kind = "blown"
                else: continue
                new = (st2, round(u2, 3))
            f = found[(field, gen(k), kind)]; f[0] += 1; f[2] += noted; f[1] = f[1] or (path.split("/")[-2], st, round(u, 3), new)
save()
print(used, "documents", len(found), "pairs", round(time.time() - start), "s; crashes", dict(crash))
