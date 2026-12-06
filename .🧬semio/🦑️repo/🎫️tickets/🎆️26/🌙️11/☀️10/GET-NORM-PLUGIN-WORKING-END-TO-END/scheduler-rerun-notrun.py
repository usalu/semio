import json, re, subprocess, sys

ticket = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated"
files = [line for line in open("/tmp/notrun.txt").read().split("\n") if line]
for attempt in range(1, 5):
    if not files:
        break
    out = f"{ticket}/rest-{attempt}"
    with open(out + ".json", "w") as stdout, open(out + ".err", "w") as stderr:
        subprocess.run(["repo", "test-file", "--json", "--", *files], stdout=stdout, stderr=stderr)
    text = open(out + ".json").read()
    report = json.loads(text[re.search(r'\{\s*"version": 1', text).start():])
    print(attempt, report["status"], report["counts"], flush=True)
    for row in report["files"]:
        if row["status"] not in ("passed", "not-run"):
            print("FAILED", row["status"], row["file"], flush=True)
    files = [row["file"] for row in report["files"] if row["status"] == "not-run"]
print("remaining", len(files), flush=True)
