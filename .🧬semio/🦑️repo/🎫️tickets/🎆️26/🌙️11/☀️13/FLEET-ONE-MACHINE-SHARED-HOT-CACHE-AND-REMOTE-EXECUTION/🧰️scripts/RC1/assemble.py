import hashlib, json, os, shutil, sys, subprocess
LIVE = "/Users/ueli/Documents/semio"
OVER = os.environ.get("OVER", "/Users/ueli/semio-wave-sp/1206/RC1/proof/live")
BASE_FROM = os.environ.get("BASE_FROM")
STAGE = sys.argv[1]
SID = sys.argv[2]
TITLE = sys.argv[3]
RC = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/"
files = [(line.strip() if line.startswith("🧰️") else RC + line.strip()) for line in sys.stdin if line.strip()]
shutil.rmtree(STAGE, ignore_errors=True)
os.makedirs(STAGE + "/base"); os.makedirs(STAGE + "/tree")
bases = {}
for rel in files:
    new = open(f"{OVER}/{rel}", "rb").read()
    live_path = f"{BASE_FROM}/{rel}" if BASE_FROM and os.path.exists(f"{BASE_FROM}/{rel}") else f"{LIVE}/{rel}"
    if os.path.exists(live_path):
        old = open(live_path, "rb").read()
        digest = hashlib.sha256(old).hexdigest()
        open(f"{STAGE}/base/{digest}", "wb").write(old)
        bases[rel] = digest
        stat = subprocess.run(["diff", live_path, f"{OVER}/{rel}"], capture_output=True, text=True).stdout.count("\n")
        print("modified", stat, "diff lines", rel.replace(RC, ""))
    else:
        bases[rel] = None
        print("new", rel.replace(RC, ""))
    dest = f"{STAGE}/tree/{rel}"
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    open(dest, "wb").write(new)
json.dump({"version": 1, "id": SID, "lane": "RC1", "title": TITLE[:200], "bases": bases, "deletes": []}, open(STAGE + "/stage.json.tmp", "w", encoding="utf8"), ensure_ascii=False, indent=2)
os.replace(STAGE + "/stage.json.tmp", STAGE + "/stage.json")
