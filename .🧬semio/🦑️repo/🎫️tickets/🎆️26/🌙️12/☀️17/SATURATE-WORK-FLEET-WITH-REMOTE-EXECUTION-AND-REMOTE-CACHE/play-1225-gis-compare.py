import base64, hashlib, json, os, subprocess, sys, time
ROOT = "/Users/ueli/Documents/semio"
TOPS = ["✏️s/🔌️plugins/🌍️gis", "🌎️hub/🧩️compositions/🌍️gis"]
SKIP = {"node_modules", "target", "dist", ".git", ".cache", "__pycache__", ".DS_Store"}


def call(verb, request):
    for attempt in range(5):
        run = subprocess.run(["repo", "fleet", "mesh", "call", "g1-m07", verb, "--input=" + json.dumps(request, ensure_ascii=False), "--language=en", "--json"], cwd=ROOT, capture_output=True, text=True)
        try:
            answer = json.loads(run.stdout)
            if answer.get("ok"):
                return answer["result"]
        except ValueError:
            pass
        print("retry", verb, run.returncode, run.stdout[:400], run.stderr[-400:], file=sys.stderr)
        time.sleep(5)
    raise SystemExit("mesh call failed")


def remote_tree():
    files, queue = {}, list(TOPS)
    while queue:
        batch, queue = queue[:40], queue[40:]
        result = call("listing", {"dirs": batch})
        if result["truncated"]:
            print("truncated", result["truncated"], file=sys.stderr)
        for row in result["rows"]:
            for name, kind, size, mtime in row["entries"] or []:
                if name in SKIP:
                    continue
                path = row["dir"] + "/" + name
                if kind == "d":
                    queue.append(path)
                else:
                    files[path] = (kind, size, mtime)
        queue += result["rest"]
        print("listed", len(files), "queued", len(queue), file=sys.stderr)
    return files


def local_tree():
    files = {}
    for top in TOPS:
        for directory, names, found in os.walk(os.path.join(ROOT, top)):
            names[:] = [n for n in names if n not in SKIP]
            for name in found:
                if name in SKIP:
                    continue
                full = os.path.join(directory, name)
                stat = os.lstat(full)
                files[os.path.relpath(full, ROOT)] = ("f", stat.st_size, stat.st_mtime * 1000)
    return files


def read(paths):
    out, queue = {}, list(paths)
    while queue:
        batch, queue = queue[:20], queue[20:]
        result = call("read", {"paths": batch})
        out.setdefault("raw", []).append(result)
    return out


if __name__ == "__main__":
    remote = remote_tree()
    local = local_tree()
    json.dump({"remote": remote, "local": local}, open(sys.argv[1], "w"), ensure_ascii=False)
    print("remote", len(remote), "local", len(local))
    print("only remote", len(set(remote) - set(local)))
    print("only local", len(set(local) - set(remote)))
    print("size differs", sum(1 for p in set(local) & set(remote) if local[p][1] != remote[p][1]))
