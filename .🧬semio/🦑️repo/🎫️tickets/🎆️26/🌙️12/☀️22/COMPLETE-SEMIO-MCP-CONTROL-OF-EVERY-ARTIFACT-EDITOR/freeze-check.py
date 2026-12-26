#!/usr/bin/env python3
"""🧊️ The one check before the freeze and again on the live tree after the landing, in this order: declared arguments,
lost names (🧰️framework, ✏️s, 🌎️hub; for a tree other than live-next also what live-next added), the lines live-next's files
written since `--since=` hold and the tree's same file lacks, `--locked` for the workspaces the components build from, the state-part contract.
Exit 1 with the reasons, real gaps (our addition is missing in a file nobody else changed, or a check fails) apart
from judgments (others changed that file too). Reads the tree only. python3 freeze-check.py
--before-build|--after-build [<tree>] [--since="2026-12-24 18:00"]. Findings judged as fine are recorded with their reason by
lost-features/accept.py in lost-features/accepted.json. Before the build a declared-argument hit of an outdated descriptor is a warning, after it an error."""
import datetime, json, os, pathlib, re, subprocess, sys

ticket = pathlib.Path(__file__).resolve().parent
repository = ticket.parents[6]
arguments = [argument for argument in sys.argv[1:] if not argument.startswith("--")]
tree = pathlib.Path(arguments[0] if arguments else repository / ".cache/native-mcp/live-next").resolve()
phases = [argument for argument in sys.argv[1:] if argument in ("--before-build", "--after-build")]
if len(phases) != 1:
    sys.exit("say which check this is: --before-build or --after-build")
trees = repository / ".cache/native-mcp"
since = next((argument.split("=", 1)[1] for argument in sys.argv[1:] if argument.startswith("--since=")), "2026-12-24 18:00")
merged = tree != trees / "live-next"
reasons, judgments = [], []


def text_of(path):
    return path.read_text(errors="replace") if path.is_file() and path.stat().st_size <= 2_000_000 else None


rehearsal = ticket / "live-tree/rehearsal.tsv"
origins = {row[2]: row[0] for row in (line.split("\t") for line in rehearsal.read_text().split("\n")) if len(row) == 3} if merged and rehearsal.exists() else {}


def changed_by_others(name):
    """🌿️ Whether the tree's text of this file holds work of others since the frozen base of 22 December: the merge took it
    from an author or joined it by hand (live-tree/rehearsal.tsv), or the live tree itself differs from that base."""
    origin = origins.get(name, "")
    return origin.startswith(("others", "read from", "by hand", "merged")) or text_of(repository / name) != text_of(trees / "src" / name)


def step(title):
    print(f"== {title}", flush=True)


step("declared arguments")
run = subprocess.run([sys.executable, str(ticket / "args-law/check.py"), "--root", str(tree), phases[0]], capture_output=True, text=True)
print(run.stdout.strip() or run.stderr.strip()[-400:])
if run.returncode != 0:
    reasons += [f"declared arguments: {line}" for line in run.stdout.split("\n") if line.startswith("error:")] or ["declared arguments: the check did not run"]

step("lost names")
accepted_path = ticket / "lost-features/accepted.json"
accepted = json.loads(accepted_path.read_text()) if accepted_path.exists() else {}
found = {}
scopes = ("🧰️framework", "✏️s", "🌎️hub")
run = subprocess.run([sys.executable, str(ticket / "lost-features/scan.py"), *[part for scope in scopes for part in ("--scope", scope)]], capture_output=True, text=True, env=dict(os.environ, LOST_TREE=str(tree), LOST_SOURCES="final-src,gateway-src" + (",live-next" if merged else "")))
if run.returncode != 0:
    reasons.append(f"lost names: the scan did not run: {run.stderr.strip()[-300:]}")
for scope in scopes if run.returncode == 0 else ():
    label = scope.encode("ascii", "ignore").decode()
    report = json.loads((ticket / f"🗑️generated/lost-features/{label}.json").read_text())
    found[label] = {"names": sorted(report["names"]), "lines": {name: sorted(lines) for name, lines in report["lines"].items()}}
    before = accepted.get(label, {"names": [], "lines": {}})
    new_names = sorted(set(found[label]["names"]) - set(before["names"]))
    new_lines = [(name, line) for name, lines in found[label]["lines"].items() for line in sorted(set(lines) - set(before["lines"].get(name, [])))]
    print(f"{scope}: {len(found[label]['names'])} names, {sum(map(len, found[label]['lines'].values()))} lines; not judged yet: {len(new_names)} names, {len(new_lines)} lines")
    for name in new_names:
        path = report["names"][name]["files"][0]
        (judgments if changed_by_others(path) else reasons).append(f"lost name {scope}: {name} (from {path})")
    per_file = {}
    for name, line in new_lines:
        per_file.setdefault(name, []).append(line)
    for name, lines in sorted(per_file.items()):
        (judgments if changed_by_others(name) else reasons).append(f"lost lines {name}: {len(lines)}, first: {lines[0][:140]}")
if merged:
    step(f"live-next files written since {since}")
    threshold = datetime.datetime.fromisoformat(since).timestamp()
    skipped = {"target", "node_modules", ".git", ".cache", "dist", ".🧬semio", "🤖️generated", "🗑️generated", "🧩️catalog"}
    written, late = 0, {}
    for base, folders, names in os.walk(trees / "live-next"):
        folders[:] = [folder for folder in folders if folder not in skipped]
        for file in names:
            source = pathlib.Path(base, file)
            if not file.endswith((".rs", ".ts", ".json", ".wit", ".toml")) or source.stat().st_mtime < threshold:
                continue
            name = str(source.relative_to(trees / "live-next"))
            text, held = text_of(source), text_of(tree / name)
            if text is None or text == text_of(trees / "src" / name):
                continue
            written += 1
            known = {line.strip() for line in (text_of(trees / "src" / name) or "").split("\n")} | {line.strip() for line in (held or "").split("\n")}
            missing = [line.strip() for line in text.split("\n") if len(line.strip()) > 30 and not line.strip().startswith(("//", "use ", "#")) and line.strip() not in known]
            missing = [line for line in missing if line not in accepted.get("since", {}).get("lines", {}).get(name, [])]
            if missing or held is None:
                late[name] = missing
                (judgments if held is not None and changed_by_others(name) else reasons).append(f"{'not in the tree' if held is None else 'lines missing'} {name}: {len(missing)}" + (f", first: {missing[0][:140]}" if missing else ""))
    (ticket / "🗑️generated/lost-features/since.json").write_text(json.dumps({"names": {}, "lines": late}, ensure_ascii=False, indent=1))
    print(f"{written} files written since then differ from the frozen base; {len(late)} of them hold lines the tree's file lacks")
step("locks")
toolchain = pathlib.Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"
environment = dict(os.environ, PATH=f"{toolchain}:{os.environ['PATH']}", RUSTC=str(toolchain / "rustc"), RUSTC_WRAPPER="", CARGO_HOME=str(repository / ".cache/native-mcp/home"))
known_locks = {"✏️s": "older than our work, needs packages this Mac's index does not know"}


def built_with(workspace):
    """🏗️ What would build with the lock of this workspace: component crates whose workspace it is, and build lists written since `--since` that name its manifest."""
    users = []
    for manifest in (tree / "🌎️hub/🧩️compositions").rglob("Cargo.toml"):
        named = re.search(r'^workspace\s*=\s*"([^"]+)"', manifest.read_text(), re.M)
        root = (manifest.parent / named.group(1)).resolve() if named else next((folder for folder in (manifest.parent, *manifest.parent.parents) if (folder / "Cargo.toml").is_file() and re.search(r"^\[workspace[\].]", (folder / "Cargo.toml").read_text(), re.M)), None)
        if root == tree / workspace:
            users.append(str(manifest.relative_to(tree)))
    named_in = re.compile(r'manifest-path["\s,=]+(\$\w+/|\S*/)?%s/Cargo\.toml' % re.escape(workspace))
    users += [str(path.relative_to(ticket)) for path in [*ticket.glob("*.sh"), *ticket.glob("*/*.sh"), *ticket.glob("🗑️generated/*/batch*.json")] if path.stat().st_mtime >= datetime.datetime.fromisoformat(since).timestamp() and named_in.search(path.read_text(errors="replace"))]
    return users


for workspace in (".", "🧰️framework", "🌎️hub", "✏️s"):
    manifest = tree / workspace / "Cargo.toml"
    if not manifest.exists():
        continue
    run = subprocess.run([str(toolchain / "cargo"), "update", "--workspace", "--offline", "--locked", "--manifest-path", str(manifest)], env=environment, cwd=manifest.parent, capture_output=True, text=True, timeout=900)
    errors = [line for line in run.stderr.split("\n") if line.startswith("error")]
    refused = run.returncode != 0 and workspace in known_locks and any("cannot update the lock file" in line for line in errors)
    users = built_with(workspace) if refused else []
    if refused and not users:
        print(f"{workspace}: known, not built ({known_locks[workspace]})")
        continue
    print(f"{workspace}: {'passes' if run.returncode == 0 else 'FAILS'}" + (f", and it is built with: {', '.join(users[:5])}" if users else ""))
    if run.returncode != 0:
        reasons.append(f"--locked {workspace}: {errors[0][:200] if errors else run.stderr.strip()[-200:]}")

step("state parts")
parts = json.loads((ticket / "state-parts-law/parts.json").read_text())["parts"]
guest = (tree / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs").read_text()
body = guest.split("async fn read_state(", 1)[-1].split("let answer = match part {", 1)[-1].split("unknown state part", 1)[0]
answered = {name for line in body.split("\n") if line.startswith('            "') for name in re.findall(r'"([^"]+)"', line.split("=>")[0].split(" if ")[0])}
missing = [part for part in parts if part not in answered]
print(f"{len(parts)} parts listed, not answered by the guest: {missing or 'none'}")
reasons += [f"state part asked for and not answered: {part}" for part in missing]

print(f"\nfreeze-check of {tree}: {'OK' if not reasons and not judgments else f'{len(reasons)} real gap(s), {len(judgments)} judgment(s) to make'}")
for title, rows in (("real gaps", reasons), ("to judge (others changed the file too)", judgments)):
    if rows:
        print(f"-- {title}")
    for row in rows:
        print(" -", row)
sys.exit(1 if reasons or judgments else 0)
