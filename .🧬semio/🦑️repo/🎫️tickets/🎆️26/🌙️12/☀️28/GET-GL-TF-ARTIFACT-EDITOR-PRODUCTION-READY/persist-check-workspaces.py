import concurrent.futures, os, re, subprocess, sys
ticket = os.path.dirname(os.path.abspath(__file__))
out = os.path.join(ticket, "🗑️generated", "workspaces")
os.makedirs(out, exist_ok=True)
mine = set(open(os.path.join(ticket, "persist-crates.txt")).read().split())
workspaces = [line for line in open(os.path.join(ticket, "persist-workspaces.txt")).read().split("\n") if line]

def check(item):
    index, workspace = item
    log = os.path.join(out, f"{index:02d}.log")
    for attempt in range(6):
        text = subprocess.run(["repo", "fleet", "run", "cargo", "check", "--on=any", "--platform=darwin-arm64", "--seconds=3600", "--lib", "--", workspace], capture_output=True, text=True, env={**os.environ, "SEMIO_LANGUAGE": "en"})
        output = text.stdout + text.stderr
        open(log, "w").write(output)
        if re.search(r"\b(Checking|Compiling|Finished) ", output):
            break
    started = {name for name in mine if re.search(rf"(Checking|Compiling) {re.escape(name)} v", output)}
    failed = re.findall(r"could not compile `([^`]+)`", output)
    print(f"{index:02d} exit={text.returncode} mine_started={sorted(started)} mine_failed={sorted(set(failed) & mine)} other_failed={sorted(set(failed) - mine)} {workspace}", flush=True)

with concurrent.futures.ThreadPoolExecutor(3) as pool:
    list(pool.map(check, enumerate(workspaces)))
print("done", flush=True)
