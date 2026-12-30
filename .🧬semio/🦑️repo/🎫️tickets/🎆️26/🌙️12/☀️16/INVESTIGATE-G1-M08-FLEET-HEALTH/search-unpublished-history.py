from pathlib import Path
import hashlib, json, re, subprocess

ticket = Path(__file__).parent
report = ticket / "unpublished-edit-audit.md"
expected = set(re.findall(r"- `([0-9a-f]{64})`: FileNotFoundError", report.read_text()))
records = [json.loads(line) for line in Path(".cache/f/unpublished-edits.jsonl").read_text().splitlines() if line]
paths = {}
for row in records:
    digest = row.get("local", {}).get("sha256")
    if digest in expected:
        paths.setdefault(row["path"], set()).add(digest)

lines = ["# Historical Git Content Search", "", "Read-only search of at most 12 commits per path from the locally available refs. Only matching source content proves a copy. Missing, unreachable, and unexamined histories remain unverified.", ""]
for path, digests in paths.items():
    command = ["repo", "tools", "exec", "--light", "git", "--"]
    try:
        log = subprocess.run(command + ["log", "--all", "-n", "12", "--format=%H", "--", path], capture_output=True, check=True, timeout=120)
        commits = log.stdout.decode().splitlines()
        found = set()
        for commit in commits:
            if not re.fullmatch(r"[a-f0-9]{40,64}", commit):
                continue
            obj = subprocess.run(command + ["show", commit + ":" + path], capture_output=True, timeout=60)
            if obj.returncode == 0:
                digest = hashlib.sha256(obj.stdout).hexdigest()
                if digest in digests:
                    found.add(digest)
        lines.append("- `" + path + "`: checked " + str(len(commits)) + " commits; matched " + (", ".join(sorted(found)) if found else "none"))
        print(path, len(commits), len(found), flush=True)
    except (OSError, subprocess.SubprocessError) as error:
        lines.append("- `" + path + "`: incomplete (" + type(error).__name__ + ")")
        print(path, type(error).__name__, flush=True)
(ticket / "unpublished-git-history.md").write_text("\n".join(lines) + "\n")
