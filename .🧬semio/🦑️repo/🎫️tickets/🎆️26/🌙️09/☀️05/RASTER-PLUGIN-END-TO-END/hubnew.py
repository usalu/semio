"""🛰️ Which files created on this machine since 27 December 05:00 the hub does not hold, by the read route used for replica
catch-up (read only): writes `hub-missing-new-files.md` with each missing file and which live files import or mount it."""
import base64, collections, datetime, hashlib, json, os, pathlib, re, subprocess, sys, time
import land

LIVE = land.REPO
since = datetime.datetime(2026, 12, 27, 5, 0).timestamp()


def candidates():
    listing = subprocess.run(["git", "-c", "core.quotepath=off", "ls-files", "-o", "--exclude-standard", "-z", "--", "🧰️framework", "✏️s", "🌎️hub"], cwd=LIVE, capture_output=True, check=True).stdout.decode().split("\0")
    for path in listing:
        file = LIVE / path
        if not path or not file.is_file() or file.is_symlink() or path.endswith((".rej", ".orig", ".lock", ".pyc")) or any(part in path for part in ("/🗑️generated/", "/target/", "node_modules")):
            continue
        status = file.lstat()
        if max(status.st_mtime, status.st_birthtime) >= since and status.st_ctime - status.st_mtime < 2:
            yield path


def read(paths):
    run = subprocess.run(["repo", "fleet", "mesh", "call", "g1-server", "read", "--input=" + json.dumps({"paths": paths}, ensure_ascii=False), "--json"], cwd=LIVE, capture_output=True, text=True, timeout=120)
    start = run.stdout.find('{"ok"')
    if start < 0:
        sys.exit(f"read returned {run.returncode}: {run.stdout[-300:]} {run.stderr[-300:]}")
    return json.JSONDecoder().raw_decode(run.stdout[start:])[0]["result"]


def main():
    wanted = list(candidates())
    missing, older, unasked, started = [], [], [], time.time()
    queue = [wanted[index:index + 60] for index in range(0, len(wanted), 60)]
    while queue and time.time() - started < 480:
        batch = queue.pop(0)
        answer = read(batch)
        answered = set()
        for row in answer["rows"]:
            answered.add(row["path"])
            if "base64" not in row:
                missing.append(row["path"])
            elif row["sha256"] != hashlib.sha256((LIVE / row["path"]).read_bytes()).hexdigest():
                older.append(row["path"])
        rest = [path for path in batch if path not in answered]
        if rest:
            if len(rest) == len(batch):
                unasked += rest
            else:
                queue.insert(0, rest)
    unasked += [path for batch in queue for path in batch]
    pathlib.Path("🗑️generated/hubnew.json").write_text(json.dumps({"asked": len(wanted), "missing": missing, "differs": older, "unanswered": unasked}, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{len(wanted)} new files here; missing on the hub {len(missing)}; present but different {len(older)}; not answered {len(unasked)}")


if __name__ == "__main__":
    main()
