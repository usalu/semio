"""📈️ Samples cores in use, free workers and remote executions once a minute into a JSONL file: python3 -I <this> <output> <samples>."""
import json, subprocess, sys, time

output, samples = sys.argv[1], int(sys.argv[2])


def read(*words):
    run = subprocess.run(["repo", *words, "--json", "--language=en"], capture_output=True, text=True, timeout=120)
    return json.loads(run.stdout)


for index in range(samples):
    started = time.time()
    try:
        hosts = read("fleet", "status", "--section=hosts")
        hosts = hosts.get("sections", {}).get("hosts", hosts)
        totals, live = hosts["totals"], [w for w in hosts["workers"] if w["state"] in ("free", "busy")]
        row = {"at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "cores": totals["cores"], "execution": totals["execution"], "workers": totals["workers"], "hubLoad": next((w["load"] for w in live if w["origin"] == "g1-server"), None)}
    except Exception as error:
        row = {"at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "error": repr(error)[:300]}
    with open(output, "a") as sink:
        sink.write(json.dumps(row) + "\n")
    time.sleep(max(0, 300 - (time.time() - started)))
