"""✅️ Checks the Pages checkout against its own site manifest: every file present with its digest, nothing extra, no file above GitHub's limit, CNAME and README unchanged. usage: python3 verify-pages.py"""
import hashlib, json, os, subprocess, sys
root = os.path.expanduser("~/Documents/sourcing.semio-tech.com")
site = json.load(open(f"{root}/semio-site.json"))
digest = lambda path: hashlib.sha256(open(path, "rb").read()).hexdigest()
wrong = [row["path"] for row in site["files"] if not os.path.isfile(f"{root}/{row['path']}") or digest(f"{root}/{row['path']}") != row["sha256"]]
found = {os.path.relpath(f"{folder}/{name}", root) for folder, _, names in os.walk(root) if ".git" not in os.path.relpath(folder, root).split(os.sep) for name in names}
extra = sorted(found - {row["path"] for row in site["files"]} - {"semio-site.json", ".publish-manifest.json", "CNAME", "README.md"})
kept = subprocess.run(["git", "diff", "--quiet", "HEAD", "--", "CNAME", "README.md"], cwd=root).returncode == 0
largest = max(row["bytes"] for row in site["files"])
print(f"site {site['site']}: {len(site['files'])} files, {site['bytes']} bytes, largest {largest}; wrong {wrong}; extra {extra}; CNAME and README unchanged {kept}")
sys.exit(bool(wrong or extra or not kept or largest > 95_000_000))
