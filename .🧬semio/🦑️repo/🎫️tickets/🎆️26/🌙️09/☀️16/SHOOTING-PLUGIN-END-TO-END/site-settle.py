"""🔁️ Bundles the site until no export is missing: a module that lacks an export its importer needs is taken from live together with its folder, because the copy then holds an older version than the importer. Stops at any other failure. Usage (repo root): python3 -I <this file> <copy>"""
import os, re, shutil, subprocess, sys

copy, ticket = os.path.abspath(sys.argv[1]), os.path.dirname(os.path.abspath(__file__))
base = os.path.join(copy, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev")
log = os.path.join(ticket, "🗑️generated/site-bundle.log")
done = set()
while True:
    with open(log, "wb") as out:
        code = subprocess.call(["sh", os.path.join(ticket, "site-bundle.sh"), "release"], stdout=out, stderr=subprocess.STDOUT)
    if code == 0:
        sys.exit(print("bundled"))
    text = open(log, encoding="utf8", errors="ignore").read()
    found = re.search(r'"(\w+)" is not exported by "([^"]+)", imported by "([^"]+)"', text) or re.search(r"Could not (load|resolve) \"?([^\s\"]+)\"?[^\n]*from \"([^\"]+)\"", text)
    tool = re.search(r"Export named '(\w+)' not found in module '([^']+)'", text)
    if not found and not tool:
        if "Terminated: 15" in text or "Killed: 9" in text:
            sys.exit("the bundler was killed: run this inside `repo capacity run --memory=1500 --cpu=4 --`")
        print("\n".join(line[:300] for line in text.split("\n") if re.search(r"rror|✗|exceed", line))[:1500])
        sys.exit(code)
    name, module, importer = found.groups() if found else (*tool.groups(), "a build tool")
    folder = os.path.dirname(os.path.relpath(os.path.normpath(os.path.join(base, module)), copy))
    if folder in done:
        sys.exit(f"still missing after sync: {name} in {module}, for {importer}")
    done.add(folder)
    taken = 0
    for source, folders, files in os.walk(folder):
        folders[:] = [entry for entry in folders if entry not in ("node_modules", "target", "🗑️generated", "🤖️generated", "🧪️tests")]
        for entry in files:
            if entry.endswith((".ts", ".tsx", ".json", ".css", ".mjs")):
                target = os.path.join(copy, source, entry)
                data = open(os.path.join(source, entry), "rb").read()
                if not os.path.exists(target) or open(target, "rb").read() != data:
                    os.makedirs(os.path.dirname(target), exist_ok=True)
                    if os.path.lexists(target):
                        os.remove(target)
                    open(target, "wb").write(data)
                    taken += 1
    print(f"{name}: {taken} files of {folder[-70:]}", flush=True)
