#!/usr/bin/env python3
"""🛬️ Lands the combined patch order of LANDING-ALL.md, some steps at a time.

    python3 land.py check           applies every step not landed yet on copies; changes nothing
    python3 land.py apply 4         lands all steps not landed yet up to and including step 4; never past the end of a group
    python3 land.py revert          undoes the last apply
    python3 land.py list            shows the steps and which have landed

The result of an apply is built on copies first. It is written only if every step applies without fuzz and no file changed meanwhile.
`landed.json` beside this file records the landed steps, the originals are kept in the ticket's generated folder.
"""
import hashlib, json, os, re, shutil, subprocess, sys, tempfile, time
from pathlib import Path

HERE = Path(__file__).resolve().parent
TICKET = HERE.parent
ROOT = Path(os.environ["LANDING_ROOT"]).resolve() if "LANDING_ROOT" in os.environ else next(folder for folder in TICKET.parents if (folder / "CLAUDE.md").is_file())
PLACE = ROOT / ".landing" if "LANDING_ROOT" in os.environ else HERE
RECORD = PLACE / "landed.json"
KEPT = PLACE / "originals" if "LANDING_ROOT" in os.environ else TICKET / "🗑️generated" / "landing"
ORDER = [
    "HOST-SUITES/host-fault-effect.patch", "SMALL-FUEL/small-fuel.patch", "IMPORT-SAFETY/import-safety.patch", "IMPORT-SAFETY/view-only-pdf.patch",
    "REMOTE-DELIVERY/remote-delivery.patch", "REMOTE-DELIVERY/folder-read-back.patch", "RUST-DELIVERY/rust-delivery.patch",
    "IMPORT-SAFETY/receipt-race.patch", "IMPORT-LANE/import-lane.patch",
    "HOST-SUITES/host-wgpu-jobs.patch", "HOST-SUITES/remove-surface-view.patch", "HOST-SUITES/host-wgpu-faults.patch", "HOST-SUITES/host-bridge-suites.patch",
    "🖥️wgpu-device-layout-seed.py", "HOST-SUITES/wgpu-rust-refusal-notice.patch", "HOST-SUITES/wgpu-rust-job-tasks.patch", "HOST-SUITES/remove-orphan-operation-publications.patch",
    "image-refusal.patch", "original-media-refusal.patch", "copied-word-gaps.patch", "import-notice.patch", "accepted-types.patch",
    "IMAGE-DROP-PASTE/command-reply-fault.patch", "IMAGE-DROP-PASTE/media-intake-react.patch", "IMAGE-DROP-PASTE/media-intake-pdf.patch",
    "IMAGE-DROP-PASTE/wgpu-original-media-browser.patch", "IMAGE-DROP-PASTE/wgpu-media-drop.patch", "IMAGE-DROP-PASTE/wgpu-browser-progress.patch", "IMAGE-DROP-PASTE/wgpu-native-media.patch",
    "IMAGE-SIZE-LIMIT/image-limits-guest.patch", "IMAGE-SIZE-LIMIT/image-limits-hosts.patch",
    "IMAGE-SHARING/image-sharing.patch",
    "ATOMIC-ADMISSION/1-hub-admission.patch", "ATOMIC-ADMISSION/2-browser-worker.patch", "ATOMIC-ADMISSION/3-rust-sync.patch", "ATOMIC-ADMISSION/4-guest-carrier.patch",
]

"""🛑️ Where a landing ends: the group's last step, and whether the group lands only as a whole."""
GROUPS = [(4, False), (9, False), (22, False), (29, False), (31, True), (32, True), (36, True)]


def chosen(name):
    """🩹️ The corrected copy `<stem>.landing.patch` beside this file, where there is one."""
    corrected = HERE / (Path(name).stem + ".landing.patch")
    return corrected if corrected.is_file() else TICKET / name


def unquote(name):
    return name[1:-1].encode().decode("unicode_escape").encode("latin1").decode("utf-8") if name.startswith('"') else name


def files(source):
    text = source.read_text(encoding="utf-8")
    if source.suffix == ".py":
        roots = {}
        for name, base, value in re.findall(r"^(\w)=(?:(\w)\+)?'([^']*)'$", text, re.M):
            roots[name] = roots.get(base, "") + value
        return [roots[root] + rest for root, rest in re.findall(r"^edit\((\w)\+'([^']*)'", text, re.M)]
    found = []
    for line in text.splitlines():
        match = re.match(r'^(?:---|\+\+\+) ("?)([ab]/.*)$', line)
        if match:
            name = unquote(match.group(1) + match.group(2).split("\t")[0])[2:]
            if name not in found:
                found.append(name)
    return found


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest() if path.is_file() else None


def run(folder, source, *options):
    if source.suffix == ".py":
        return subprocess.run([sys.executable, "-I", str(source)], cwd=folder, capture_output=True)
    return subprocess.run(["patch", "-p1", "-F0", "-s", "-f", "--no-backup-if-mismatch", "-d", str(folder), *options], input=source.read_bytes(), capture_output=True)


def record():
    return json.loads(RECORD.read_text(encoding="utf-8")) if RECORD.is_file() else []


def build(folder, last):
    """🧪️ Applies every open step up to `last` on copies in `folder`; answers the steps and the digests before and after."""
    done = {step for entry in record() for step in entry["steps"]}
    steps = [number for number in range(1, last + 1) if number not in done]
    names = {name for number in steps for name in files(chosen(ORDER[number - 1]))}
    for name in names:
        place = ROOT / name
        if place.is_symlink() or not place.parent.resolve().is_relative_to(ROOT):
            sys.exit(f"REFUSED: {name} is a link or lies outside the tree. Nothing was changed.")
        if place.is_file():
            (folder / name).parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(place, folder / name)
    before = {name: digest(folder / name) for name in names}
    for number in steps:
        source = chosen(ORDER[number - 1])
        answer = run(folder, source)
        if answer.returncode:
            sys.exit(f"REFUSED at step {number}, {source.name}:\n{answer.stdout.decode()}{answer.stderr.decode()}\nNothing was changed.")
        print(f"applies  {number:2}  {source.relative_to(TICKET)}  ({len(files(source))} files)")
    return steps, before, {name: digest(folder / name) for name in names}


def check():
    with tempfile.TemporaryDirectory() as temporary:
        build(Path(temporary), len(ORDER))


def put(source, place):
    place.parent.mkdir(parents=True, exist_ok=True)
    beside = place.with_name(place.name + ".landing")
    shutil.copyfile(source, beside)
    if place.is_file():
        shutil.copymode(place, beside)
    os.replace(beside, place)


def apply(last):
    with tempfile.TemporaryDirectory() as temporary:
        folder = Path(temporary)
        steps, before, after = build(folder, last)
        if not steps:
            return print("Nothing left to land up to this step.")
        first = min(steps)
        end, whole = next(group for group in GROUPS if group[0] >= first)
        if last > end:
            sys.exit(f"Steps {first} to {end} are one group: land them, compile and test, then go on. Nothing was changed.")
        if whole and last != end:
            sys.exit(f"Steps {first} to {end} land only together. Nothing was changed.")
        changed = [name for name, value in before.items() if digest(ROOT / name) != value]
        if changed:
            sys.exit("Changed by someone else meanwhile, nothing was written:\n" + "\n".join(changed))
        kept = KEPT / f"{steps[0]:02}-{steps[-1]:02}"
        if kept.exists():
            sys.exit(f"{kept} still holds the originals of an earlier run; move it away first. Nothing was changed.")
        for name, value in before.items():
            if value is not None:
                (kept / name).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(ROOT / name, kept / name)
        entries = record() + [{"steps": steps, "at": time.strftime("%Y-%m-%d %H:%M:%S"), "sources": {str(number): digest(chosen(ORDER[number - 1])) for number in steps}, "kept": str(kept), "before": before, "after": after}]
        RECORD.parent.mkdir(parents=True, exist_ok=True)
        RECORD.write_text(json.dumps(entries, ensure_ascii=False, indent=1), encoding="utf-8")
        for name, value in after.items():
            if value == before[name]:
                continue
            if value is None:
                (ROOT / name).unlink()
            else:
                put(folder / name, ROOT / name)
    wrong = [name for name, value in after.items() if digest(ROOT / name) != value]
    print(f"Landed steps {steps[0]} to {steps[-1]}, {sum(after[name] != before[name] for name in after)} files.")
    if wrong:
        sys.exit("Changed by someone else during the write, look at them now:\n" + "\n".join(wrong))


def revert():
    entries = record()
    if not entries:
        sys.exit("Nothing has landed.")
    entry = entries[-1]
    before, after, kept = entry["before"], entry["after"], Path(entry["kept"])
    edited = [name for name in after if digest(ROOT / name) not in (before[name], after[name])]
    if edited:
        sys.exit("Edited since, nothing was reverted:\n" + "\n".join(edited))
    for name in after:
        if before[name] is not None:
            put(kept / name, ROOT / name)
        elif (ROOT / name).is_file():
            (ROOT / name).unlink()
    RECORD.write_text(json.dumps(entries[:-1], ensure_ascii=False, indent=1), encoding="utf-8")
    kept.rename(kept.with_name(kept.name + time.strftime("-reverted-%H%M%S")))
    print(f"Reverted steps {entry['steps'][0]} to {entry['steps'][-1]}.")


def show():
    done = {step: entry["at"] for entry in record() for step in entry["steps"]}
    for number, name in enumerate(ORDER, 1):
        print(f"{number:2}  {done.get(number, 'open'):19}  {chosen(name).relative_to(TICKET)}")


if __name__ == "__main__":
    command = sys.argv[1:] or ["check"]
    if command[0] == "apply" and len(command) == 2 and command[1].isdigit() and 1 <= int(command[1]) <= len(ORDER):
        apply(int(command[1]))
    elif command in (["check"], ["revert"], ["list"]):
        {"check": check, "revert": revert, "list": show}[command[0]]()
    else:
        sys.exit(__doc__)
