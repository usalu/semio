import copy
import json
import re
import sys

fixture = json.load(sys.stdin)


def read(row):
    invocation = copy.deepcopy(fixture["invocation"])
    invocation.update(row.get("invocation", {}))
    selector = invocation["selector"]
    selector.update(row.get("selector", {}))
    authority = invocation["authority"]
    authority.update(row.get("authority", {}))
    compiler, store, capacity = (authority[key] for key in ("compiler", "store", "capacity"))
    for name in ("compiler", "store", "capacity"):
        authority[name].update(row.get(name, {}))
    harness = fixture["evidence"] | row.get("harness", {})
    target = selector["target"]
    selection = [selector[key] for key in ("digest", "manifest", "package")]
    selection += [target["kind"], target.get("name"), selector["filter"]]
    custody = [authority[key] for key in ("platform", "arch", "triple")]
    custody += [[compiler[k] for k in ("generation", "program", "sysroot", "linker")],
                [store["allocation"], store["backing"]], [capacity["id"], capacity["parallelism"]]]
    identity = [invocation[key] for key in ("version", "worker", "nonce")]
    identity += [selection, invocation["binary"], invocation["implementationDigest"], custody]
    terminal = [harness[key] for key in ("verdict", "exitCode", "executed", "ignored", "executableDigest", "terminalDigest")]
    shape = (selector.keys() == fixture["invocation"]["selector"].keys()
             and terminal[2:4] == [1, 0]
             and all(re.fullmatch(r"[a-f0-9]{64}", digest) for digest in terminal[-2:]))
    accepted = (shape and invocation == fixture["invocation"]
                and (terminal[0] == "passed") == (terminal[1] == 0)
                and "tamper" not in row and "signing" not in row)
    return dict(invocation=invocation, harness=harness,
                text=json.dumps([identity, terminal], ensure_ascii=False, separators=(",", ":")),
                accept=accepted, shape=shape)


json.dump([read(row) for row in fixture["cases"]], sys.stdout)
