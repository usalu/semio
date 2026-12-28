"""🚚️ Applies the lists that wait for the end of the running start, group by group: each group entirely or not at all.

Run: python3 -I -B apply-after-picture.py --dry-run | --apply | --back  [--root <folder>] [--group <tool|site|batch00>]…
--root applies to a copy of the tree. --back restores what the last --apply wrote, as long as nothing changed it since.
The backup lies under <root>/.cache/after-picture/, one flat folder per run.
"""
import glob, hashlib, importlib.util, json, os, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
GROUPS = [
    ("tool", ["component-reuse-driver", "component-reuse-stages", "playground-check"]),
    ("site", ["static-site", "browser-store-lane", "new-drawing", "browser-store-library", "browser-store-durability", "browser-store-topbar", "browser-store-session", "after-picture-fixes", "language-switch"]),
    ("batch00", ["limit-refusal", "history-room", "history-room-gaps", "history-room-open"]),
    ("trap", ["trap-encoder"]),
    ("lost", ["stuck-admission-phase", "lost-gesture-law"]),
    ("w1", ["native-holds-once"]),
    ("w2", ["refusal-phases", "refusal-shell", "refusal-map-order", "refusal-jobs"]),
    ("w4", ["empty-birth", "undo-truth"]),
    ("w6", ["photo-reduce"]),
    ("w7", ["number-field-rounding", "utility-group-labels"]),
    ("w8", ["select-on-v"]),
    ("w9", ["labels-export-defaults"]),
    ("w9b", ["labels-section-titles", "inspector-one-geometry", "admission-stall-ends"]),
    ("w10", ["dxf-astral-characters", "picture-names"]),
    ("w11", ["draw-tools-ungrouped"]),
    ("w12", ["draw-refusal-notices"]),
    ("w13", ["double-click-nodes"]),
    ("w14", ["raster-export-spans"]),
    ("w15", ["quantum-export-pdf"]),
    ("w16", ["import-image-refusals"]),
    ("w17", ["gesture-new-press"]),
    ("trap2", ["trap-close-demand"]),
    ("trap3", ["trap-encoder-size", "trap-close-demand-2"]),
    ("store", ["browser-store-fixes"]),
    ("t2", ["text-weight"]),
    ("t3", ["picture-metadata"]),
    ("t4", ["picture-bytes-core", "picture-bytes-producers", "picture-bytes-rows", "picture-bytes-typescript", "picture-bytes-fixtures", "picture-bytes-readers"]),
    ("t5", ["picture-bytes-port", "picture-bytes-one-cache"]),
    ("t6", ["paged-imports"]),
    ("t11", ["svg-path-steps"]),
    ("t10", ["text-path-bounds"]),
    ("t12", ["picture-bytes-notices"]),
    ("t13", ["trace-luma-span"]),
    ("t14", ["format-steps"]),
    ("t15", ["append-save"]),
    ("t16", ["flat-shape-drag"]),
    ("t8", ["layer-buttons"]),
    ("t17", ["group-selects-group"]),
    ("t18", ["fresh-history"]),
    ("t19", ["history-index"]),
    ("t20", ["picture-bytes-sqlite-tables"]),
    ("t21", ["folded-golden"]),
    ("t22", ["history-bench"]),
    ("t23", ["text-weight-sqlite-columns"]),
    ("t24", ["gradient-fits-layer"]),
    ("t25", ["boolean-skips-empty"]),
    ("t26", ["unrun-draw-tests"]),
    ("t27", ["load-with-live-operations-law"]),
    ("t28", ["hydration-retirement-diagnostic"]),
    ("t29", ["check-in-load-law"]),
    ("t30", ["load-ends-live-operations"]),
    ("t31", ["load-ends-writes-law"]),
    ("t32", ["retained-advance-diagnostic"]),
    ("t33", ["merge-with-gesture-law"]),
    ("t34", ["load-then-view-command-law"]),
    ("t35", ["worker-idle-bound"]),
    ("t36", ["worker-idle-bound-law"]),
    ("t37", ["press-after-fill-edit-law"]),
    ("t38", ["unknown-window-refused"]),
    ("t39", ["never-opened-golden"]),
    ("t40", ["huge-fuel-load-law"]),
    ("t41", ["check-in-law-admission"]),
    ("t42", ["huge-fuel-load-law-running-clock"]),
    ("t43", ["turn-slice-ceiling-law"]),
    ("t44", ["turn-slice-ceiling"]),
    ("t45", ["history-edit-op-limit"]),
    ("t46", ["guest-turn-fuel-ceiling"]),
    ("t47", ["fuel-not-truncated-on-32-bit"]),
    ("t48", ["hydration-batch-ends-without-progress"]),
    ("t49", ["history-edit-op-laws"]),
    ("t50", ["json-import-law"]),
    ("t51", ["archive-load-progress-trace"]),
    ("t52", ["producer-retire-stays-retiring"]),
    ("t53", ["load-refuses-queued-writes-law"]),
    ("t54", ["load-refuses-queued-writes"]),
    ("t55", ["image-import-loan"]),
    ("t56", ["picture-reopen"]),
    ("t57", ["picture-sweep-law"]),
    ("t58", ["press-after-pencil-stroke-law"]),
    ("t59", ["stroke-region-without-union"]),
    ("t60", ["shell-effect-shows-notice"]),
    ("t61", ["worker-fault-shows-cause"]),
    ("t62", ["pencil-strokes-keep-memory-flat-law"]),
    ("t63", ["freehand-tools-stay"]),
    ("t62", ["type-ahead-keys"]),
    ("t63", ["edit-bytes-limit"]),
    ("t64", ["lost-gesture"]),
    ("t65", ["tool-choice"]),
    ("t66", ["static-title-after-merge"]),
    ("t67", ["guest-callers-after-merge"]),
    ("t68", ["lane-bounded-bypass"]),
    ("t69", ["gesture-lanes-per-root"]),
    ("t70", ["tool-key-holds-press"]),
    ("t71", ["tool-click-order-law"]),
    ("t72", ["tool-click-order"]),
    ("t75", ["late-editor-keeps-words-law"]),
    ("t73", ["late-editor-keeps-words"]),
    ("t74", ["picker-extensions"]),
    ("t76", ["stuck-program-cover"]),
    ("t77", ["interrupted-gestures"]),
    ("a063-1", ["lone-group-becomes-root"]),
    ("a063-2", ["held-arrow-key"]),
    ("a063-3", ["inspector-live-effects"]),
    ("a063-4", ["inspector-live-paint"]),
    ("t79", ["idle-poll-gives-way"]),
    ("t80", ["awaited-job-drive"]),
    ("t81", ["idle-while-jobs-outstanding"]),
    ("t82", ["started-job-drive"]),
    ("t83", ["save-and-open-keys"]),
    ("t84", ["plus-zooms"]),
    ("t85", ["order-by-arrows"]),
    ("t86", ["success-words"]),
    ("t87", ["import-asks-before-replacing"]),
    ("t78", ["changed-nothing-core", "changed-nothing-wire"]),
    ("a063-park", ["park-waiting-operations"]),
    ("a063-frame", ["frame-select-with-select"]),
    ("a063-lasso", ["lasso-takes-inside"]),
    ("a063-dbl", ["double-click-edit-nodes"]),
    ("a063-lane", ["lasso-lane-keeps-path"]),
    ("a063-keys", ["editing-keys-under-every-tool"]),
    ("a063-reach", ["unmounted-feature-laws"]),
    ("a063-imp", ["import-takes-its-files"]),
    ("a063-bool", ["boolean-tool-goes"]),
    ("a063-bool2", ["boolean-tool-guard"]),
    ("a063-combine", ["context-menu-combine"]),
    ("a063-borrow", ["grab-marquee-borrow"]),
    ("a063-made", ["made-is-selected"]),
    ("a063-escape", ["escape-keeps-the-draft"]),
    ("a063-night", ["night-law-cures"]),
    ("a063-full", ["full-cache-keeps-the-picture"]),
    ("a063-thick", ["thick-line-module"]),
    ("a063-c1", ["centre-line-data"]),
    ("a063-c2", ["centre-line-point"]),
    ("a063-c3", ["centre-line-frame"]),
    ("a063-c4", ["centre-line-lasso"]),
    ("a063-c5", ["centre-line-placement"]),
    ("a063-c6", ["centre-line-switch"]),
    ("a063-lines", ["full-cache-keeps-the-picture", "thick-line-module", "centre-line-data", "centre-line-point", "centre-line-frame", "centre-line-lasso", "centre-line-placement", "centre-line-switch"]),
]
PLANS = {"history-room": "🧱️plan-history-room.md"}


def option(name):
    return [sys.argv[at + 1] for at, word in enumerate(sys.argv[:-1]) if word == name]


def sha(data):
    return None if data is None else hashlib.sha256(data).hexdigest()


def read(root, rel):
    try:
        with open(os.path.join(root, rel), "rb") as handle:
            return handle.read()
    except (FileNotFoundError, IsADirectoryError, NotADirectoryError):
        return None


def write(root, rel, data, mode=None):
    path = os.path.join(root, rel)
    if data is None:
        if os.path.exists(path):
            os.remove(path)
        return
    os.makedirs(os.path.dirname(path), exist_ok=True)
    if mode is None and os.path.exists(path):
        mode = os.stat(path).st_mode & 0o777
    partial = path + ".partial"
    with open(partial, "wb") as handle:
        handle.write(data)
    if mode is not None:
        os.chmod(partial, mode)
    os.replace(partial, path)


def plans(root):
    """The joint check's readers of lists and Markdown plans, pointed at `root`."""
    spec = importlib.util.spec_from_file_location("all_plans", os.path.join(HERE, "check-all-plans.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.ROOT = root
    return module


class Stage:
    """What one group changes, on top of the groups staged before it."""

    def __init__(self, root, below):
        self.root, self.below, self.files, self.read, self.done, self.faults = root, below, {}, {}, 0, []

    def now(self, rel):
        if rel in self.files:
            return self.files[rel]
        if rel in self.below:
            return self.below[rel]
        data = read(self.root, rel)
        self.read.setdefault(rel, sha(data))
        return data

    def put(self, rel, data):
        self.now(rel)
        self.read.setdefault(rel, sha(read(self.root, rel)))
        self.files[rel] = data


def entries(module, name):
    """(moves, edits, new files, deletes, open items) of one list or plan."""
    if name in PLANS:
        before = set(module.new_files)
        edits, prose = module.blocks(name, PLANS[name], {})
        made = [(rel, body) for rel, (_, body) in module.new_files.items() if rel not in before]
        return [], edits, made, [], []
    path = os.path.join(HERE, "🧾️edits", name + ".json")
    with open(path, encoding="utf-8") as handle:
        plan = json.load(handle)
    edits = [(edit["file"], edit["find"], edit["replace"], "edit " + str(edit["id"]), 1) for edit in plan["edits"]]
    moves = [(move["from"], move["to"]) for move in plan.get("moves", [])]
    return moves, edits, [], plan.get("deletes", []), plan.get("open", [])


def stage(module, root, names, below):
    staged = Stage(root, below)
    module.overlay.clear()
    module.overlay.update({rel: data.decode("utf-8") for rel, data in below.items() if data is not None and text(data)})
    applied_before = []
    for name in names:
        try:
            moves, edits, made, deletes, left = entries(module, name)
        except (OSError, ValueError, KeyError) as error:
            staged.faults.append((name, "-", "unreadable: " + str(error)))
            continue
        for source, target in moves:
            data, there = staged.now(source), staged.now(target)
            if data is None and there is not None:
                applied_before.append(name)
            elif data is None:
                staged.faults.append((name, source, "move: the source is missing"))
            elif there is not None and there != data:
                staged.faults.append((name, target, "move: the target exists with other content"))
            else:
                staged.put(target, data)
                staged.put(source, None)
                if text(data):
                    module.overlay[target] = data.decode("utf-8")
        for rel, body in made:
            there = staged.now(rel)
            if there is None:
                staged.put(rel, body.encode("utf-8"))
                module.overlay[rel] = body
            elif there != body.encode("utf-8"):
                staged.faults.append((name, rel, "new file: exists with other content"))
        for rel, old, new, place, wanted in edits:
            data = staged.now(rel)
            if data is None:
                staged.faults.append((name, rel, place + ": no such file"))
                continue
            body = data.decode("utf-8")
            count = body.count(old)
            if count != wanted:
                hint = "; the new text is already there" if new and new in body else ""
                staged.faults.append((name, rel, f"{place}: find occurs {count} times, not {wanted}{hint}"))
                continue
            staged.done += 1
            after = body.replace(old, new)
            staged.put(rel, after.encode("utf-8"))
            module.overlay[rel] = after
        for gone in deletes:
            data = staged.now(gone["path"])
            if data is None or sha(read(root, gone["path"])) != gone["sha256"]:
                staged.faults.append((name, gone["path"], "delete: absent or changed since the list read it"))
            else:
                staged.put(gone["path"], None)
        if left:
            print(f"  {name}: {len(left)} item(s) of this list are still open and not applied")
    return staged


def text(data):
    try:
        data.decode("utf-8")
        return True
    except UnicodeDecodeError:
        return False


def unparsable(staged):
    """Every staged text that does not parse, as faults of the group: TypeScript and TSX by esbuild, JSON strictly, Rust by rustc's parser
    (`-Z unpretty=normal`), or by the bracket check of `check-all-plans.py` where no such rustc runs. One fault and nothing of the group is written."""
    faults, scripts = [], []
    repository = os.path.abspath(os.path.join(HERE, *[".."] * 7))
    for rel, data in staged.files.items():
        if data is None or not rel.endswith((".ts", ".tsx", ".mts", ".json", ".rs")):
            continue
        source = data.decode("utf-8")
        if rel.endswith(".json"):
            try:
                json.loads(source)
            except ValueError as error:
                faults.append(("parse (strict JSON)", rel, str(error)))
        elif rel.endswith(".rs"):
            with tempfile.NamedTemporaryFile("w", suffix=".rs", delete=False, encoding="utf-8") as held:
                held.write(source)
            run = subprocess.run(["rustc", "--edition", "2024", "-Z", "unpretty=normal", held.name], cwd=repository, capture_output=True, text=True) if shutil.which("rustc") else None
            os.remove(held.name)
            if run is not None and (run.returncode == 0 or "error:" in run.stderr and "rustup" not in run.stderr and "-Z" not in run.stderr):
                if run.returncode:
                    faults.append(("parse (rustc)", rel, " ".join(run.stderr.split("\n")[:2])))
            else:
                module = plans(repository)
                wrong = module.unbalanced(module.blanked(source, True))
                if wrong:
                    faults.append(("parse (bracket check, no rustc parser)", rel, f"line {wrong[0]}: unbalanced {wrong[1]}"))
        else:
            scripts.append({"path": rel, "text": source})
    if scripts:
        cached = sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")) + glob.glob(os.path.expanduser("~/.cache/semio/runtimes/bun/*/bun")))
        runtime = shutil.which("bun") or (cached[-1] if cached else shutil.which("node"))
        run = subprocess.run([runtime, os.path.join(HERE, "parse-scripts.mjs")], input=json.dumps({"root": repository, "files": scripts}), capture_output=True, text=True) if runtime else None
        if run is None or run.returncode:
            faults.append(("parse (esbuild)", "-", "the script parser did not run: " + ("no bun or node" if run is None else run.stderr[-200:])))
        else:
            faults += [("parse (esbuild)", fault["path"], fault["error"]) for fault in json.loads(run.stdout)]
    return faults


def backups(root):
    return os.path.join(root, ".cache", "after-picture")


def record(root, names, applied):
    """Keeps `🧾️edits/applied.json`, which the joint check reads to skip what the tree already holds."""
    path = os.path.join(root, os.path.relpath(HERE, os.path.abspath(os.path.join(HERE, *[".."] * 7))), "🧾️edits", "applied.json")
    if not os.path.isdir(os.path.dirname(path)):
        return
    try:
        with open(path, encoding="utf-8") as handle:
            held = json.load(handle)
    except FileNotFoundError:
        held = []
    held = [name for name in held if name not in names] + (list(names) if applied else [])
    with open(path, "w", encoding="utf-8") as handle:
        json.dump(held, handle, indent=1)


def apply(root, group, staged):
    changed = sorted(rel for rel, data in staged.files.items() if sha(data) != staged.read[rel])
    moved_on = [rel for rel in changed if sha(read(root, rel)) != staged.read[rel]]
    if moved_on:
        print(f"  {group}: NOT applied, changed while it was staged: " + ", ".join(moved_on))
        return False
    folder = os.path.join(backups(root), f"{time.time_ns()}-{group}")
    os.makedirs(folder)
    rows = []
    for rel in changed:
        before, mode = read(root, rel), None
        if before is not None:
            mode = os.stat(os.path.join(root, rel)).st_mode & 0o777
            with open(os.path.join(folder, sha(before)), "wb") as handle:
                handle.write(before)
        rows.append({"path": rel, "before": sha(before), "after": sha(staged.files[rel]), "mode": mode})
    with open(os.path.join(folder, "manifest.json"), "w", encoding="utf-8") as handle:
        json.dump({"group": group, "files": rows}, handle, ensure_ascii=False, indent=1)
    written = []
    try:
        for row in rows:
            write(root, row["path"], staged.files[row["path"]], row["mode"])
            written.append(row)
    except OSError as error:
        for row in written:
            write(root, row["path"], None if row["before"] is None else read(folder, row["before"]), row["mode"])
        os.replace(folder, folder + "-failed")
        print(f"  {group}: NOT applied, {error}; what was written is restored")
        return False
    print(f"  {group}: applied, {len(rows)} files, backup {folder}")
    return True


def back(root, wanted):
    top = backups(root)
    runs = sorted((name for name in os.listdir(top) if name.split("-", 1)[1] in wanted), reverse=True) if os.path.isdir(top) else []
    failed = 0
    for name in runs:
        folder = os.path.join(top, name)
        with open(os.path.join(folder, "manifest.json"), encoding="utf-8") as handle:
            manifest = json.load(handle)
        later = [row["path"] for row in manifest["files"] if sha(read(root, row["path"])) not in (row["after"], row["before"])]
        if later:
            failed += 1
            print(f"  {manifest['group']}: NOT restored, changed since it was applied: " + ", ".join(later))
            continue
        for row in manifest["files"]:
            write(root, row["path"], None if row["before"] is None else read(folder, row["before"]), row["mode"])
        os.replace(folder, folder + "-restored")
        record(root, dict(GROUPS)[manifest["group"]], False)
        print(f"  {manifest['group']}: restored, {len(manifest['files'])} files")
    if not runs:
        print("  nothing to restore")
    return 1 if failed else 0


def main():
    modes = [mode for mode in ("--dry-run", "--apply", "--back") if mode in sys.argv]
    if len(modes) != 1:
        print(__doc__)
        return 2
    root = os.path.abspath((option("--root") or [os.path.join(HERE, *[".."] * 7)])[0])
    wanted = option("--group") or [group for group, _ in GROUPS]
    if modes[0] == "--back":
        return back(root, wanted)
    module, below, blocked = plans(root), {}, 0
    for group, names in GROUPS:
        if group not in wanted:
            continue
        staged = stage(module, root, names, below)
        if not staged.faults:
            staged.faults = unparsable(staged)
        for name, rel, why in staged.faults:
            print(f"  {group} {name}: {why} [{rel}]")
        if staged.faults:
            blocked += 1
            print(f"  {group}: blocked, {len(staged.faults)} fault(s); nothing of it is applied")
            continue
        print(f"  {group}: fits, {staged.done} edits, {len(staged.files)} files ({' → '.join(names)})")
        if modes[0] == "--apply" and not apply(root, group, staged):
            blocked += 1
            continue
        below.update(staged.files)
        if modes[0] == "--apply":
            record(root, names, True)
    return 1 if blocked else 0


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    sys.exit(main())
