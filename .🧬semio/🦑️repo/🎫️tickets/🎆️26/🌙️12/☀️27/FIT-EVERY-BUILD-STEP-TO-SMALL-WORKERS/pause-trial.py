#!/usr/bin/env python3
"""🧪️ Trial of one or more stages on ONE paused Mac worker, with the way back. Standard library only; made for macOS.

  state   --state DIR                       BEFORE the pause: note everything that decides about receiving and publishing;
                                            refuses a machine that does not publish (the attestation in the store)
  wanted  --stage S [--stage S] --out FILE  the stage paths to ask the hub for, for `before --hub`
  before  --state DIR --stage S [--stage S] [--hub ANSWER]  save the shared text of every stage path and set the mark
  put     --state DIR --backup FILE         write the stage text; FILE records the backup, or that nothing is unsent
  back    --state DIR                       restore exactly the saved state, modification times included
  wanted  --state DIR --out FILE [--everything]             the stage paths and all that changed since the mark
  list    --paths FILE --out ANSWER         on the hub: answer for exactly the paths of FILE (read only)
  compare --state DIR --hub ANSWER [--hub-moved-ok] [--everything]   this machine against the hub; exit 1 on a difference
  state-compare --state DIR                 AFTER syncing is on again: receiving on and publishing as noted, else exit 1

The order is: state, pause, before, put, back, wanted, list on the hub, compare, sync on, state-compare.
--backup FILE is JSON: {"version":1,"originId":"<this machine>","complete":true,"compared":true}
or {"version":1,"originId":"<this machine>","nothingUnsent":true}.
--root is the worktree (default: the current folder); DIR and FILE lie outside it. It never switches syncing.
Exit: 0 done, 1 differences, 2 refused, 3 interrupted.

The mark is the time of the pause (.cache/f/sync.json), or the time of `before` if that is earlier. `wanted` and
`compare` find a file or folder by its modification OR status change time, minus a few seconds. A folder that
was found has its names compared with the hub's, so a deleted file is missed there. A folder whose status
changed without its names changing (renamed, moved) is searched and reported to its leaves. They refuse if the
machine restarted or the clock was set back since `before`; --everything then asks for every shared path.
NOT seen: a clock set back and set right again between two commands; a folder moved over another of the same
name AND changed, with older files more than one level down.

What counts as shared follows `🚧️boundary` of the shared worktree (root .gitignore only, .cache/f, 🗑️generated,
litter, nested git checkouts and refused names stay local). Differences to the replica:
  - of .git only HEAD, packed-refs and refs are looked at, not .git/objects (content addressed, never overwritten);
  - case collisions are folded with str.casefold, not the replica's own table.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import re
import stat
import subprocess
import sys
import time
import unicodedata

PATH_LIMIT = 256
ILLEGAL = re.compile(r'[<>:"|?*\\\x00-\x1f\x7f-\x9f]')
RESERVED = re.compile(r"(?:CON|PRN|AUX|NUL|CONIN\$|CONOUT\$|CLOCK\$|COM[1-9\u00b9\u00b2\u00b3]|LPT[1-9\u00b9\u00b2\u00b3])\Z")
POSIX = {"alpha": "A-Za-z", "digit": "0-9", "alnum": "A-Za-z0-9", "upper": "A-Z", "lower": "a-z", "space": "\\t\\n\\v\\f\\r ", "blank": "\\t ", "punct": "!-/:-@\\[-`{-~", "xdigit": "0-9A-Fa-f", "cntrl": "\\x00-\\x1f\\x7f", "print": " -~", "graph": "!-~", "word": "A-Za-z0-9_"}


class Refusal(Exception):
    pass


def parse_class(chars, start):
    j, negate, items, first = start + 1, False, "", True
    if j < len(chars) and chars[j] in "!^":
        negate, j = True, j + 1
    while j < len(chars):
        char = chars[j]
        if char == "]" and not first:
            if items == "" and not negate:
                return "(?!)", j + 1
            return "[" + ("^/" if negate else "") + items + "]", j + 1
        first = False
        if char == "[" and j + 1 < len(chars) and chars[j + 1] == ":":
            close = next((k for k in range(j + 2, len(chars) - 1) if chars[k] == ":" and chars[k + 1] == "]"), -1)
            name = "" if close < 0 else "".join(chars[j + 2:close])
            if name in POSIX:
                items, j = items + POSIX[name], close + 2
                continue
        if char == "\\" and j + 1 < len(chars):
            j += 1
            char = chars[j]
        if j + 2 < len(chars) and chars[j + 1] == "-" and chars[j + 2] != "]":
            high, skip = chars[j + 2], 3
            if high == "\\" and j + 3 < len(chars):
                high, skip = chars[j + 3], 4
            if ord(char) <= ord(high):
                items += re.escape(char) + "-" + re.escape(high)
            j += skip
            continue
        items += re.escape(char)
        j += 1
    return None


def translate(glob):
    chars, source, i = list(glob), "", 0
    while i < len(chars):
        char = chars[i]
        if char == "*":
            end = i
            while end + 1 < len(chars) and chars[end + 1] == "*":
                end += 1
            after = chars[end + 1] if end + 1 < len(chars) else None
            if end > i and (i == 0 or chars[i - 1] == "/") and after in (None, "/"):
                if after == "/":
                    source, i = source + "(?:.*/)?", end + 2
                else:
                    source, i = source + (".*" if i == 0 else ".+"), end + 1
                continue
            source, i = source + "[^/]*", end + 1
            continue
        if char == "?":
            source, i = source + "[^/]", i + 1
            continue
        if char == "[":
            parsed = parse_class(chars, i)
            if parsed:
                source, i = source + parsed[0], parsed[1]
                continue
        if char == "\\" and i + 1 < len(chars):
            i += 1
        source, i = source + re.escape(chars[i]), i + 1
    return source


class Ignore:
    """The root .gitignore as the replica compiles it: case sensitive, last matching rule wins."""

    def __init__(self, text):
        self.anchored, self.named, self.cache = [], [], {}
        index = 0
        for raw in text.split("\n"):
            line = raw[:-1] if raw.endswith("\r") else raw
            end = len(line)
            while end > 0 and line[end - 1] == " ":
                end -= 1
            if end < len(line):
                slashes = 0
                while slashes < end and line[end - 1 - slashes] == "\\":
                    slashes += 1
                if slashes % 2 == 1:
                    end += 1
            line = line[:end]
            if line == "" or line.startswith("#"):
                continue
            negate = line.startswith("!")
            line = line[1:] if negate else line
            directory_only = line.endswith("/")
            line = line[:-1] if directory_only else line
            anchored = "/" in line
            line = line[1:] if line.startswith("/") else line
            if line == "":
                continue
            rule = (index, negate, directory_only, re.compile(translate(line), re.DOTALL))
            (self.anchored if anchored else self.named).append(rule)
            index += 1

    def decide(self, path, is_directory):
        name = path[path.rfind("/") + 1:]
        best = self.cache.get((name, is_directory))
        if best is None:
            best = (-1, False)
            for index, negate, directory_only, expression in reversed(self.named):
                if (is_directory or not directory_only) and expression.fullmatch(name):
                    best = (index, not negate)
                    break
            self.cache[(name, is_directory)] = best
        for index, negate, directory_only, expression in reversed(self.anchored):
            if index <= best[0]:
                break
            if (is_directory or not directory_only) and expression.fullmatch(path):
                return not negate
        return best[1]

    def ignores(self, path, is_directory):
        path = path.rstrip("/")
        cut = path.find("/")
        while cut > 0:
            if self.decide(path[:cut], True):
                return True
            cut = path.find("/", cut + 1)
        return path != "" and self.decide(path, is_directory)


def local_only(path):
    if path == ".cache/f" or path.startswith(".cache/f/"):
        return True
    return any(unicodedata.normalize("NFC", part).replace("\ufe0f", "") == "\U0001f5d1generated" for part in path.split("/"))


def litter(path):
    return any(part == ".DS_Store" or part.startswith("._") for part in path.split("/"))


def refused_name(path):
    if path != unicodedata.normalize("NFC", path):
        return "not-nfc"
    if len(path.encode("utf-16-le")) // 2 > PATH_LIMIT:
        return "too-long"
    parts = path.split("/")
    if any(len(part.encode()) > 255 for part in parts):
        return "component-too-long"
    if ILLEGAL.search(path):
        return "illegal-character"
    if any(part.endswith((".", " ")) for part in parts if part):
        return "trailing-dot-or-space"
    if any(part[:1].lower() in "cpanl" and RESERVED.match(part.split(".")[0].rstrip(" ").upper()) for part in parts if part):
        return "reserved-name"
    return None


def unsafe_link(path, target):
    normal = target.replace("\\", "/")
    if normal == "" or "\0" in normal or normal.startswith("/") or re.match(r"[A-Za-z]:", normal):
        return True
    depth = len(path.split("/")) - 1
    for part in normal.split("/"):
        if part == "..":
            depth -= 1
            if depth < 0:
                return True
        elif part not in ("", "."):
            depth += 1
    return False


def git_shared(path):
    parts = path.split("/")
    if parts[0] != ".git":
        return False
    rest = parts[1:]
    if not rest:
        return True
    if rest[-1].endswith(".lock"):
        return False
    if len(rest) == 1 and rest[0] in ("HEAD", "packed-refs"):
        return True
    if rest[0] not in ("refs", "objects"):
        return False
    if rest[0] == "objects":
        return not rest[-1].startswith("tmp_") and "/".join(rest) != "objects/info/alternates"
    ref = "/".join(rest)
    return not any(ref == root or ref.startswith(root + "/") for root in ("refs/codex", "refs/copilot"))


def shared(path, is_directory, ignore):
    if local_only(path) or litter(path):
        return False
    if path == ".git" or path.startswith(".git/"):
        return git_shared(path) and refused_name(path) is None
    return ".git" not in path.split("/") and not ignore.ignores(path, is_directory) and refused_name(path) is None


def on_disk(root, path):
    return os.path.join(root, *path.split("/"))


def digest(data):
    return hashlib.sha256(data).hexdigest()


def state_of(root, path):
    """The state of one path: absent, a file (checksum, executable) or a link (target)."""
    try:
        info = os.lstat(on_disk(root, path))
    except (FileNotFoundError, NotADirectoryError):
        return {"k": "absent"}
    if stat.S_ISLNK(info.st_mode):
        return {"k": "link", "t": os.readlink(on_disk(root, path))}
    if not stat.S_ISREG(info.st_mode):
        return {"k": "other"}
    hasher = hashlib.sha256()
    with open(on_disk(root, path), "rb") as handle:
        for chunk in iter(lambda: handle.read(1 << 20), b""):
            hasher.update(chunk)
    return {"k": "file", "s": hasher.hexdigest(), "x": bool(info.st_mode & 0o111)}


def read_ignore(root):
    with open(os.path.join(root, ".gitignore"), "rb") as handle:
        return Ignore(handle.read().decode("utf-8", "replace"))


def say(text):
    print(text, file=sys.stderr, flush=True)


def admitted(path, is_directory, ignore):
    """Whether one name of an admitted folder is shared."""
    if local_only(path) or litter(path):
        return False
    if path == ".git" or path.startswith(".git/"):
        if not git_shared(path) or path == ".git/objects" or (path == ".git" and not is_directory):
            return False
    elif ignore.decide(path, is_directory):
        return False
    return not refused_name(path)


def join(directory, name):
    return directory + "/" + name if directory else name


def entries_of(root, directory):
    with os.scandir(on_disk(root, directory) if directory else root) as entries:
        return sorted(entries, key=lambda item: item.name)


def nested_checkout(directory, items):
    return bool(directory) and any(item.name == ".git" for item in items)


def is_shared_leaf(root, path, item):
    if item.is_symlink():
        return not unsafe_link(path, os.readlink(on_disk(root, path)))
    return item.is_file(follow_symlinks=False)


def changed(root, ignore, since):
    """The shared files and folders (ending in /) with a modification or status change time of `since` or later."""
    files, folders, pending, seen = set(), set(), [("", False)], 0
    while pending:
        directory, everything = pending.pop()
        items = entries_of(root, directory)
        if nested_checkout(directory, items):
            continue
        info = os.lstat(on_disk(root, directory) if directory else root)
        everything = everything or bool(directory) and info.st_ctime_ns >= since > info.st_mtime_ns
        if everything or max(info.st_mtime_ns, info.st_ctime_ns) >= since:
            folders.add(directory + "/")
        for item in items:
            path = join(directory, item.name)
            seen += 1
            if seen % 20000 == 0:
                say(f"looking: {seen} entries, {len(files)} files and {len(folders)} folders changed")
            if item.is_dir(follow_symlinks=False):
                if admitted(path, True, ignore):
                    pending.append((path, everything))
                continue
            if not everything:
                info = item.stat(follow_symlinks=False)
                if max(info.st_mtime_ns, info.st_ctime_ns) < since:
                    continue
            if admitted(path, False, ignore) and is_shared_leaf(root, path, item):
                files.add(path)
    return files, folders


class Tree:
    """Names looked up byte for byte, although the file system folds case."""

    def __init__(self, root):
        self.root, self.ignore, self.listed = root, read_ignore(root), {}

    def entries(self, directory):
        if directory not in self.listed:
            try:
                self.listed[directory] = {item.name: item for item in entries_of(self.root, directory)}
            except (FileNotFoundError, NotADirectoryError):
                self.listed[directory] = {}
        return self.listed[directory]

    def find(self, path):
        """The spelling of `path` here: itself, a twin that differs only in U+FE0F, or None."""
        directory, parts = "", path.split("/")
        for number, part in enumerate(parts, 1):
            entries = self.entries(directory)
            name = part if part in entries else next((other for other in entries if bare(other) == bare(part)), None)
            if name is None or (number < len(parts) and not entries[name].is_dir(follow_symlinks=False)):
                return None
            directory = join(directory, name)
        return directory

    def holds_shared(self, directory):
        pending = [directory]
        while pending:
            directory = pending.pop()
            entries = self.entries(directory)
            if nested_checkout(directory, entries.values()):
                continue
            for item in entries.values():
                path = join(directory, item.name)
                if item.is_dir(follow_symlinks=False):
                    if admitted(path, True, self.ignore):
                        pending.append(path)
                elif admitted(path, False, self.ignore) and is_shared_leaf(self.root, path, item):
                    return True
        return False

    def names(self, directory):
        """The shared names of one folder with their kind, or None if it is not a shared folder here."""
        if directory and (self.find(directory) != directory or not os.path.isdir(on_disk(self.root, directory)) or os.path.islink(on_disk(self.root, directory)) or nested_checkout(directory, self.entries(directory).values())):
            return None
        found, folded = {}, set()
        for name, item in self.entries(directory).items():
            path, is_directory = join(directory, name), item.is_dir(follow_symlinks=False)
            if not admitted(path, is_directory, self.ignore) or name.casefold() in folded:
                continue
            folded.add(name.casefold())
            if self.holds_shared(path) if is_directory else is_shared_leaf(self.root, path, item):
                found[name] = "folder" if is_directory else "file"
        return found

    def answer(self, path):
        """The row of one asked path: a folder (ending in /) by its names, anything else by its state."""
        if path.endswith("/"):
            names = self.names(path[:-1])
            return {"k": "absent"} if names is None else {"k": "folder", "n": names}
        actual = self.find(path)
        if actual == path:
            return state_of(self.root, path)
        return {"k": "absent"} if actual is None else {"k": "absent", "twin": actual, "other": state_of(self.root, actual)}


def read_states(root, paths, what):
    pool = concurrent.futures.ThreadPoolExecutor(8)
    rows = {}
    try:
        for done, (path, state) in enumerate(zip(paths, pool.map(lambda item: state_of(root, item), paths)), 1):
            rows[path] = state
            if done % 5000 == 0:
                say(f"{what}: {done}/{len(paths)}")
    finally:
        pool.shutdown(wait=True, cancel_futures=True) if sys.version_info >= (3, 9) else pool.shutdown()
    return rows


SLACK_NS = 5_000_000_000
DRIFT_PER_NS = 10_000


def clock():
    """Wall time, a time nobody can set that runs on while asleep, and which start of the machine this is."""
    steady = getattr(time, "CLOCK_BOOTTIME", None) if sys.platform.startswith("linux") else time.CLOCK_MONOTONIC_RAW
    if sys.platform == "darwin":
        boot = subprocess.run(["/usr/sbin/sysctl", "-n", "kern.bootsessionuuid"], capture_output=True, text=True, check=True).stdout.strip()
    else:
        with open("/proc/sys/kernel/random/boot_id", encoding="ascii") as handle:
            boot = handle.read().strip()
    return {"wallNs": time.time_ns(), "steadyNs": time.clock_gettime_ns(steady), "boot": boot}


def since_mark(manifest):
    """The earliest file time that counts as changed; refuses if the file times since the mark cannot be trusted."""
    then, now = manifest["clock"], clock()
    way = "A change could be missed. Run `wanted` and `compare` with --everything."
    if now["boot"] != then["boot"]:
        raise Refusal(f"the machine restarted since `before`: nobody can tell whether the clock was set back. {way}")
    elapsed = now["steadyNs"] - then["steadyNs"]
    slack = SLACK_NS + elapsed // DRIFT_PER_NS
    back = elapsed - (now["wallNs"] - then["wallNs"])
    if back > slack:
        raise Refusal(f"the clock was set back by about {back // 1_000_000_000} s since `before`: what changed since then can carry a time from before the mark. {way}")
    return manifest["markNs"] - slack


def sync_file(handle):
    handle.flush()
    os.fsync(handle.fileno())


SELECTOR = "\ufe0f"
AGAIN = "Ask for the file again, as a file written by the script."


def damaged(text):
    """A name that lost bytes on its way: the replacement character, or text that is no UTF-8."""
    try:
        text.encode("utf-8")
    except UnicodeError:
        return True
    return "\ufffd" in text


def whole_names(names, where):
    first = next((name for name in sorted(names) if damaged(name)), None)
    if first is not None:
        raise Refusal(f"damaged name in {where}: {first.encode('utf-8', 'backslashreplace').decode()}\n{AGAIN} Nothing was judged, deleted or restored.")


def bare(path):
    return path.replace(SELECTOR, "")


def no_selector_twin(root, path):
    """A missing name whose sibling differs only in U+FE0F was renamed or spelled differently here: never create, delete or restore beside it."""
    folder = root
    for part in path.split("/"):
        try:
            names = os.listdir(folder)
        except (FileNotFoundError, NotADirectoryError):
            return
        twin = None if part in names else next((name for name in names if bare(name) == bare(part)), None)
        if twin is not None:
            raise Refusal(f"name differs only in U+FE0F here: wanted {part.encode('unicode_escape').decode()}, found {twin.encode('unicode_escape').decode()} (stage path {path})")
        folder = os.path.join(folder, part)


def write_file(path, data):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    temporary = f"{path}.{os.getpid()}.tmp"
    with open(temporary, "wb") as handle:
        handle.write(data)
        sync_file(handle)
    os.replace(temporary, path)


def write_list(path, rows, origin, **header):
    lines = [json.dumps(dict(header, pauseTrialList=1, originId=origin, atMs=int(time.time() * 1000)))]
    whole_names(list(rows) + [name for row in rows.values() for name in row.get("n", {})], "the files of this machine")
    lines += [json.dumps(dict(rows[name], p=name), ensure_ascii=False) for name in sorted(rows)]
    body = ("\n".join(lines) + "\n").encode()
    write_file(path, body + (json.dumps({"rows": len(rows), "sha256": digest(body)}) + "\n").encode())
    return digest(body)


def read_list(path):
    try:
        with open(path, "rb") as handle:
            data = handle.read()
        lines = data.split(b"\n")
        rows, broken = {}, None
        for number, line in enumerate(lines[1:-2], 2):
            try:
                row = json.loads(line.decode("utf-8"))
                rows[row.pop("p")] = row
            except (ValueError, KeyError):
                broken = broken or f"line {number}: {line.decode('utf-8', 'replace')[:200]}"
        if broken:
            raise Refusal(f"the list {path} holds a damaged path, {broken}\n{AGAIN}")
        whole_names(list(rows) + [name for row in rows.values() for name in [row.get("t", ""), row.get("twin", ""), *row.get("n", {})]], f"the list {path}")
        header, footer = json.loads(lines[0].decode("utf-8")), json.loads(lines[-2].decode("utf-8"))
        body = data[:len(data) - len(lines[-2]) - 1]
        if header.get("pauseTrialList") != 1 or lines[-1] != b"" or footer != {"rows": len(rows), "sha256": digest(body)}:
            raise ValueError("cut off or changed: the count or the checksum at its end does not fit")
        header["sha256"] = footer["sha256"]
    except (OSError, ValueError, AttributeError, IndexError, TypeError) as error:
        raise Refusal(f"the list {path} is not whole: {error}\n{AGAIN}")
    return header, rows


def answer_list(root, asked, out):
    header, rows = read_list(asked)
    tree, answers = Tree(root), {}
    for number, path in enumerate(sorted(rows), 1):
        parts = [] if path == "/" else path.rstrip("/").split("/")
        if (path != "/" and not parts) or any(part in ("", ".", "..") for part in parts) or local_only("/".join(parts)):
            raise Refusal(f"unsafe asked path: {path}")
        answers[path] = tree.answer(path)
        if number % 5000 == 0:
            say(f"answered: {number}/{len(rows)}")
    write_list(out, answers, machine(root), asked=header["sha256"])
    say(f"answered {len(answers)} paths in {out}")


def read_json(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def outside(root, path, what):
    real, base = os.path.realpath(path), os.path.realpath(root)
    if real == base or real.startswith(base + os.sep):
        raise Refusal(f"{what} must lie outside the worktree: {path}")


def machine(root):
    try:
        origin = read_json(on_disk(root, ".cache/f/machine.json"))["originId"]
    except (OSError, ValueError, KeyError, TypeError):
        raise Refusal("no .cache/f/machine.json with an originId: not a fleet worktree")
    return origin


def not_the_hub(root):
    origin = machine(root)
    if origin == "g1-server" or origin.endswith("-server"):
        raise Refusal(f"this is the hub ({origin}); the trial runs on one worker only")
    return origin


def paused(root):
    try:
        switch = read_json(on_disk(root, ".cache/f/sync.json"))
        if switch.get("intent") == "temporary":
            raise Refusal('the pause is marked "temporary", which a healer lifts; pause with the gate verb `sync-off`')
        if switch.get("version") == 1 and switch.get("enabled") is False:
            return
    except (OSError, ValueError, AttributeError):
        pass
    raise Refusal("syncing is not paused (.cache/f/sync.json must say enabled false); pause this machine first")


def no_marker(root):
    if os.path.exists(on_disk(root, ".cache/f/boot/rebaseline.json")):
        raise Refusal("a receive-only marker exists (.cache/f/boot/rebaseline.json): a file written now would count as an edit and be published")


def safe_stage_path(root, path, ignore):
    parts = path.split("/")
    if os.path.isabs(path) or any(part in ("", ".", "..", ".git") for part in parts):
        raise Refusal(f"unsafe stage path: {path}")
    whole_names([path], "the stage")
    no_selector_twin(root, path)
    if not shared(path, False, ignore):
        raise Refusal(f"stage path is not shared (ignored, local or refused): {path}")
    for cut in range(1, len(parts) + 1):
        if os.path.islink(on_disk(root, "/".join(parts[:cut]))):
            raise Refusal(f"stage path crosses a symbolic link: {path}")


def read_stages(root, stages):
    """Each path of the stages with its base checksum, its new text (None: deleted) and the new executable bit."""
    ignore, result = read_ignore(root), {}
    for stage in stages:
        try:
            meta = read_json(os.path.join(stage, "stage.json"))
            bases, deletes = meta["bases"], set(meta.get("deletes", []))
        except (OSError, ValueError, KeyError) as error:
            raise Refusal(f"no readable stage.json in {stage}: {error}")
        tree = os.path.join(stage, "tree")
        present = {os.path.relpath(os.path.join(folder, name), tree).replace(os.sep, "/") for folder, _, names in os.walk(tree) for name in names if not litter(name)}
        paths = set(bases) | deletes | present
        for path in sorted(paths):
            earlier = result.get(path)
            if earlier is not None and (path not in bases or bases[path] != (None if earlier[1] is None else digest(earlier[1]))):
                raise Refusal(f"two stages hold the same path and the later one is not built on the earlier one: {path}")
            safe_stage_path(root, path, ignore)
            if path in deletes:
                new, executable = None, False
            elif path in present:
                with open(on_disk(tree, path), "rb") as handle:
                    new = handle.read()
                executable = bool(os.stat(on_disk(tree, path)).st_mode & 0o111)
            else:
                raise Refusal(f"{stage} names {path} but holds no text and no delete for it")
            result[path] = (bases.get(path) if earlier is None else earlier[0], new, executable)
    if not result:
        raise Refusal("the stages hold no path")
    return result


DECIDING = (".cache/f/sync.json", ".cache/f/boot/rebaseline.json", ".cache/f/boot/resynced.json", ".cache/f/machine.json")
ATTEST_MILLISECONDS = 600_000


def noted_file(path):
    try:
        with open(path, "rb") as handle:
            data = handle.read()
    except (FileNotFoundError, NotADirectoryError):
        return {"present": False}
    return {"present": True, "sha256": digest(data), "text": data[:65536].decode("utf-8", "replace")}


def optional_json(path):
    try:
        return read_json(path)
    except (OSError, ValueError):
        return None


def sealed_in_store(store, sha256):
    """Whether a sealed snapshot of the store holds this native binary; with one, a daemon start publishes."""
    code = os.path.join(store, "v1", "bootstrap", "code")
    try:
        names = os.listdir(code)
    except OSError:
        return None
    for name in names:
        seal = optional_json(os.path.join(code, name, "sealed.json"))
        files = seal.get("files") if isinstance(seal, dict) else None
        if any(str(row.get("path", "")).startswith("bin/repo-") and row.get("sha256") == sha256 for row in files or []):
            return True
    return False


def deciding_state(root, entry_folder, store):
    """Every file that decides about receiving and publishing, and what follows from them."""
    origin = machine(root)
    record = optional_json(on_disk(root, ".cache/f/machine.json")) or {}
    store = store or record.get("storeRoot")
    files = {name: noted_file(on_disk(root, name)) for name in DECIDING}
    for name in ("engine", "native/gate.json", "native/repo.digest"):
        files["entry:" + name] = noted_file(os.path.join(entry_folder, *name.split("/")))
    for name in ("retired.json", "parked.json"):
        files["store:" + name] = noted_file(os.path.join(str(store), "v1", "origins", origin, name))
    try:
        with open(os.path.join(entry_folder, "native", "repo"), "rb") as handle:
            binary = digest(handle.read())
    except OSError:
        binary = None
    attest = optional_json(os.path.join(str(store), "v1", "origins", origin, "attest.json")) or {}
    age = time.time() * 1000 - attest.get("wallMs", 0)
    ground = attest.get("publishGround")
    child = (optional_json(os.path.join(entry_folder, "state.json")) or {}).get("child") or {}
    switch = optional_json(on_disk(root, ".cache/f/sync.json"))
    return {
        "originId": origin,
        "files": files,
        "receiving": not files[".cache/f/sync.json"]["present"] or bool(isinstance(switch, dict) and switch.get("enabled") is True),
        "publishing": "unknown (the attestation is old or missing)" if age > ATTEST_MILLISECONDS or not ground else "ok" if ground == "ok" else "off: " + ground,
        "nativeBinary": binary,
        "nativeDaemon": child.get("native"),
        "sealInStore": sealed_in_store(str(store), binary) if binary else None,
    }


def note_state(root, state, entry_folder, store):
    outside(root, state, "--state")
    not_the_hub(root)
    target = os.path.join(state, "state-note.json")
    if os.path.exists(target):
        raise Refusal(f"{target} exists; it is never overwritten")
    now = deciding_state(root, entry_folder, store)
    if not now["receiving"]:
        raise Refusal("syncing is already paused: the state has to be noted BEFORE the pause")
    if now["files"][".cache/f/boot/rebaseline.json"]["present"]:
        raise Refusal("not a machine for this trial: it carries a receive-only marker (.cache/f/boot/rebaseline.json) and sends nothing")
    if now["publishing"] != "ok" or now["nativeDaemon"] is not True:
        raise Refusal(f"not a machine for this trial: it must run the native daemon and publish normally (publishing: {now['publishing']}, native daemon: {now['nativeDaemon']})")
    write_file(target, json.dumps(dict(now, atMs=int(time.time() * 1000)), ensure_ascii=False, indent=1).encode())
    print(f"receiving: on\npublishing: {now['publishing']}\nnative daemon: {now['nativeDaemon']}\nseal for the binary in the store: {now['sealInStore']}")
    if now["sealInStore"] is not True:
        print("WARNING: the store holds no seal for this binary: a daemon restart could switch publishing OFF.")
    return 0


def noted(state):
    try:
        return read_json(os.path.join(state, "state-note.json"))
    except (OSError, ValueError) as error:
        raise Refusal(f"no noted state in {state} (run `state` before pausing): {error}")


def state_compare(root, state, entry_folder, store):
    outside(root, state, "--state")
    not_the_hub(root)
    then, now = noted(state), deciding_state(root, entry_folder, store)
    wrong = [f"{key}: noted {then[key]!r}, now {now[key]!r}" for key in ("originId", "receiving", "publishing", "nativeBinary", "nativeDaemon", "sealInStore") if then[key] != now[key]]
    for name, row in then["files"].items():
        if name != ".cache/f/sync.json" and row.get("sha256") != now["files"].get(name, {}).get("sha256"):
            wrong.append(f"changed: {name}")
    if now["publishing"].startswith("unknown"):
        wrong.append("publishing cannot be told: no fresh attestation in the store")
    if wrong:
        print("NOT as noted:\n  " + "\n  ".join(wrong))
        print("PAUSE syncing again now (sync-off), then look.")
        return 1
    print(f"as noted: receiving on, publishing {now['publishing']}. Run it again after 15 minutes and after any daemon restart.")
    return 0


def strict_text(path):
    try:
        with open(path, "rb") as handle:
            data = handle.read()
        text = data.decode("utf-8")
    except (OSError, UnicodeError) as error:
        raise Refusal(f"{path} is not readable as UTF-8: {error}")
    line = next((line for line in text.split("\n") if damaged(line)), None)
    if line is not None:
        raise Refusal(f"damaged name in {path}: {line[:200]}\nAsk for the backup's record and list again, as files.")
    return data


def backed_up(root, state, backup):
    if not backup:
        raise Refusal("put needs --backup: the record that this machine's backup is complete and compared, or that nothing is unsent")
    if not os.path.exists(backup):
        raise Refusal(f"{backup} does not say that the backup of {machine(root)} is complete and compared: there is no such file")
    strict_text(backup)
    record = optional_json(backup)
    mine = isinstance(record, dict) and record.get("version") == 1 and record.get("originId") == machine(root)
    if not mine or not (record.get("nothingUnsent") is True or record.get("complete") is True and record.get("compared") is True):
        raise Refusal(f"{backup} does not say that the backup of {machine(root)} is complete and compared")
    noted_backup = {"path": os.path.abspath(backup), "sha256": digest(strict_text(backup))}
    if "list" in record:
        listed = os.path.join(os.path.dirname(os.path.abspath(backup)), str(record["list"]))
        if digest(strict_text(listed)) != record.get("listSha256"):
            raise Refusal(f"the backup's list {listed} is cut off or changed: its checksum is not the recorded one")
        noted_backup["listSha256"] = record["listSha256"]
    write_file(os.path.join(state, "backup.json"), json.dumps(noted_backup).encode())


def set_mark(root, state):
    """A file written now; the mark is its time, or the time of the pause if that is earlier."""
    mark = os.path.join(state, "mark")
    write_file(mark, b"mark\n")
    return min(os.stat(mark).st_mtime_ns, os.stat(on_disk(root, ".cache/f/sync.json")).st_mtime_ns)


def parents(path):
    parts = path.split("/")[:-1]
    return ["/".join(parts[:cut]) for cut in range(1, len(parts) + 1)]


def before(root, state, stages, hub):
    outside(root, state, "--state")
    origin = not_the_hub(root)
    paused(root)
    noted(state)
    no_marker(root)
    if os.path.exists(os.path.join(state, "manifest.json")):
        raise Refusal(f"{state} already holds a saved state; it is never overwritten")
    mark, started = set_mark(root, state), clock()
    entries, missing = [], set()
    for number, (path, (base, new, executable)) in enumerate(sorted(read_stages(root, stages).items())):
        now = state_of(root, path)
        if now["k"] not in ("absent", "file") or now.get("s") != base:
            raise Refusal(f"this machine does not hold the text the stage was made from: {path}")
        entry = {"p": path, "saved": now, "new": {"k": "absent"}}
        if now["k"] == "file":
            info = os.stat(on_disk(root, path))
            with open(on_disk(root, path), "rb") as handle:
                data = handle.read()
            if digest(data) != now["s"]:
                raise Refusal(f"changed while it was saved: {path}")
            write_file(os.path.join(state, "saved", str(number)), data)
            entry.update(mode=stat.S_IMODE(info.st_mode), mtime=info.st_mtime_ns)
        if new is not None:
            write_file(os.path.join(state, "new", str(number)), new)
            mode = entry.get("mode", 0o755 if executable else 0o644)
            entry["new"] = {"k": "file", "s": digest(new), "x": bool(mode & 0o111)}
            entry["newMode"] = mode
        missing.update(directory for directory in parents(path) if not os.path.isdir(on_disk(root, directory)))
        entry["n"] = number
        entries.append(entry)
    if hub:
        _, rows = read_list(hub)
        lacking = [entry["p"] for entry in entries if entry["p"] not in rows]
        if lacking:
            raise Refusal(f"the hub's answer {hub} lacks stage paths, ask again with `wanted --stage`: {lacking[0]}")
        write_list(os.path.join(state, "hub-before.jsonl"), rows, "hub")
    elif os.path.exists(os.path.join(state, "hub-before.jsonl")):
        os.remove(os.path.join(state, "hub-before.jsonl"))
    tree = Tree(root)
    folders = {directory + "/": tree.names(directory) or {} for directory in sorted({directory for entry in entries for directory in parents(entry["p"])} | {""})}
    manifest = {"root": os.path.realpath(root), "originId": origin, "entries": entries, "madeDirectories": sorted(missing), "folders": folders, "markNs": mark, "clock": started}
    write_file(os.path.join(state, "manifest.json"), json.dumps(dict(manifest, check=sealed(manifest)), ensure_ascii=False).encode())
    say(f"saved {len(entries)} stage paths and set the mark in {state}. Syncing was not touched.")
    if not hub:
        say("no --hub answer: compare cannot tell hub changes of stage paths from local ones later.")
    return 0


def sealed(manifest):
    return digest(json.dumps(manifest, sort_keys=True).encode())


def load(root, state):
    try:
        manifest = read_json(os.path.join(state, "manifest.json"))
        whole_names([entry["p"] for entry in manifest["entries"]] + manifest["madeDirectories"] + [name for names in manifest["folders"].values() for name in names], f"the saved state {state}")
        if manifest.pop("check") != sealed(manifest):
            raise ValueError("its checksum does not fit")
    except (OSError, ValueError, KeyError, TypeError) as error:
        raise Refusal(f"no whole saved state in {state} (run `before`): {error}")
    if manifest["root"] != os.path.realpath(root) or manifest["originId"] != machine(root):
        raise Refusal("the saved state belongs to another worktree or machine")
    return manifest


def apply(root, state, side, backup=None):
    """Writes side `saved` or `new` to every stage path, each one atomically, after all of them were judged."""
    outside(root, state, "--state")
    not_the_hub(root)
    paused(root)
    no_marker(root)
    manifest = load(root, state)
    if side == "new":
        backed_up(root, state, backup)
    entries, ignore = manifest["entries"], read_ignore(root)
    foreign = []
    for entry in entries:
        safe_stage_path(root, entry["p"], ignore)
        if state_of(root, entry["p"]) not in (entry["saved"], entry["new"]):
            foreign.append(entry["p"])
        if entry[side]["k"] == "file":
            with open(os.path.join(state, side, str(entry["n"])), "rb") as handle:
                if digest(handle.read()) != entry[side]["s"]:
                    raise Refusal(f"the {side} copy in {state} is damaged: {entry['p']}")
    if foreign:
        raise Refusal("neither the saved nor the stage text (someone changed it; move your version aside first), nothing written:\n  " + "\n  ".join(foreign))
    temporary = on_disk(root, ".cache/f/tmp/pause-trial")
    os.makedirs(temporary, exist_ok=True)
    for entry in entries:
        target, want = on_disk(root, entry["p"]), entry[side]
        if want["k"] == "absent":
            if os.path.lexists(target):
                os.remove(target)
            continue
        with open(os.path.join(state, side, str(entry["n"])), "rb") as handle:
            data = handle.read()
        part = os.path.join(temporary, str(entry["n"]))
        with open(part, "wb") as handle:
            handle.write(data)
            sync_file(handle)
        os.chmod(part, entry["mode"] if side == "saved" else entry["newMode"])
        if side == "saved":
            os.utime(part, ns=(entry["mtime"], entry["mtime"]))
        os.makedirs(os.path.dirname(target), exist_ok=True)
        os.replace(part, target)
    if side == "saved":
        for directory in sorted(manifest["madeDirectories"], key=len, reverse=True):
            try:
                os.rmdir(on_disk(root, directory))
            except OSError:
                pass
    wrong = [entry["p"] for entry in entries if state_of(root, entry["p"]) != entry[side]]
    if wrong:
        raise Refusal("written but not as wanted:\n  " + "\n  ".join(wrong))
    say(f"{len(entries)} stage paths now hold the {'saved' if side == 'saved' else 'stage'} text. Syncing was not touched; do not switch it on before `compare` allows it.")
    return 0


def asked_paths(root, state, stages, out, everything):
    """Writes the paths to ask the hub for."""
    outside(root, out, "--out")
    if state is None:
        rows = {path: {} for path in read_stages(root, stages)}
        write_list(out, rows, machine(root))
    else:
        outside(root, state, "--state")
        not_the_hub(root)
        paused(root)
        manifest = load(root, state)
        files, folders = changed(root, read_ignore(root), 0 if everything else since_mark(manifest))
        files.update(entry["p"] for entry in manifest["entries"])
        rows = {path: {} for path in files | folders}
        write_list(out, rows, machine(root))
        with open(out, "rb") as handle:
            write_file(os.path.join(state, "wanted.jsonl"), handle.read())
        say(f"{len(files)} files (stage paths included) and {len(folders)} folders")
    say(f"{len(rows)} paths to ask for in {out}. On the hub: list --paths <this file> --out <answer>")
    return 0


def compare(root, state, hub, moved_ok, everything):
    outside(root, state, "--state")
    not_the_hub(root)
    paused(root)
    manifest = load(root, state)
    wanted_file = os.path.join(state, "wanted.jsonl")
    if not os.path.exists(wanted_file):
        raise Refusal("run `wanted` first")
    asked_header, asked = read_list(wanted_file)
    header, theirs = read_list(hub)
    if header.get("asked") != asked_header["sha256"] or set(theirs) != set(asked):
        raise Refusal(f"{hub} does not answer for exactly the paths of the last `wanted`; ask the hub again")
    hub_before_file = os.path.join(state, "hub-before.jsonl")
    hub_before = read_list(hub_before_file)[1] if os.path.exists(hub_before_file) else None
    if moved_ok and hub_before is None:
        raise Refusal("--hub-moved-ok needs the hub's answer given to `before`")
    tree = Tree(root)
    found_files, found_folders = changed(root, tree.ignore, 0 if everything else since_mark(manifest))
    new = sorted((found_files | found_folders) - set(asked))
    if new:
        raise Refusal(f"changed since `wanted`, run `wanted` and ask the hub again: {len(new)} paths, first {new[0]}")
    staged = {entry["p"]: entry for entry in manifest["entries"]}
    absent = {"k": "absent"}
    mine = read_states(root, sorted(path for path in asked if not path.endswith("/")), "checksums")
    local, moved, twins = {}, {}, {}
    for path, here in mine.items():
        there = theirs[path]
        if "twin" in there:
            twins[(path, there["twin"])] = here == there["other"]
            if path not in staged:
                continue
            there = absent
        unreverted = path in staged and here != staged[path]["saved"]
        if unreverted:
            local[path] = "stage path, not put back"
        elif here != there:
            kind = "only here" if there == absent else "only on the hub" if here == absent else "differs"
            (moved if path in staged and hub_before is not None and here == hub_before[path] else local)[path] = kind
    for folder in sorted(path for path in asked if path.endswith("/")):
        directory = folder.rstrip("/")
        names, others = tree.names(directory) or {}, theirs[folder].get("n", {})
        only_here, only_there = sorted(set(names) - set(others)), sorted(set(others) - set(names))
        for name in [name for name in only_there if any(bare(name) == bare(other) for other in only_here)]:
            other = next(other for other in only_here if bare(other) == bare(name))
            pair = (join(directory, other), join(directory, name))
            twins.setdefault(pair, None)
            only_here.remove(other)
            only_there.remove(name)
        only_here = [name for name in only_here if join(directory, name) not in staged]
        only_there = [name for name in only_there if join(directory, name) not in staged]
        for name in only_here:
            if not any(join(directory, name) == pair[0] for pair in twins):
                local.setdefault(join(directory, name) + ("/" if names[name] == "folder" else ""), "only here")
        for name in only_there:
            path = join(directory, name) + ("/" if others[name] == "folder" else "")
            if any(join(directory, name) == pair[1] for pair in twins):
                continue
            hub_added = folder in manifest["folders"] and name not in manifest["folders"][folder]
            (moved if hub_added else local).setdefault(path, "only on the hub")
        for name in sorted(set(names) & set(others)):
            if names[name] != others[name]:
                local.setdefault(join(directory, name), "differs")
    for title, rows in (("DIFFERS HERE (would be published, merged or set back)", local), ("CHANGED ON THE HUB ONLY since `before`", moved)):
        if rows:
            print(f"{title}: {len(rows)}")
            for path, kind in sorted(rows.items()):
                print(f"  {kind}: {path}")
    if twins:
        print(f"NAMES THAT DIFFER ONLY IN U+FE0F (neither gone nor new; nothing is deleted or restored for them): {len(twins)}")
        for (mine_name, their_name), same in sorted(twins.items()):
            content = "content not compared" if same is None else "same content" if same else "content differs too"
            print(f"  here {mine_name.encode('unicode_escape').decode()}\n  hub  {their_name.encode('unicode_escape').decode()}  ({content})")
    age = int(time.time() - header.get("atMs", 0) / 1000)
    print(f"compared {len(mine)} files and {len(asked) - len(mine)} folders; hub answer: {age} s old, made on {header.get('originId')}")
    if not twins and not local and (not moved or moved_ok):
        print("syncing MAY be switched on" + (" (the hub's changes arrive then)" if moved else ""))
        return 0
    print("syncing must STAY paused")
    return 1


def main(argv):
    parser = argparse.ArgumentParser(description="trial of stages on one paused machine", allow_abbrev=False)
    parser.add_argument("command", choices=["list", "state", "wanted", "before", "put", "back", "compare", "state-compare"])
    parser.add_argument("--root", default=".")
    parser.add_argument("--state")
    parser.add_argument("--stage", action="append", default=[])
    parser.add_argument("--hub")
    parser.add_argument("--out")
    parser.add_argument("--paths")
    parser.add_argument("--everything", action="store_true")
    parser.add_argument("--hub-moved-ok", action="store_true")
    parser.add_argument("--backup")
    parser.add_argument("--entry", default=os.environ.get("SEMIO_FLEET_ENTRY_DIR") or os.path.expanduser("~/Library/Application Support/semio/fleet/entry"))
    parser.add_argument("--store")
    args = parser.parse_args(argv)
    root = os.path.abspath(args.root)
    try:
        if args.command == "list":
            if not args.out or not args.paths:
                raise Refusal("list needs --paths and --out")
            outside(root, args.out, "--out")
            answer_list(root, args.paths, args.out)
            return 0
        if args.command == "wanted":
            if not args.out or bool(args.state) == bool(args.stage):
                raise Refusal("wanted needs --out and either --state or --stage")
            return asked_paths(root, args.state, args.stage, args.out, args.everything)
        if not args.state:
            raise Refusal(f"{args.command} needs --state")
        if args.command == "state":
            return note_state(root, args.state, args.entry, args.store)
        if args.command == "state-compare":
            return state_compare(root, args.state, args.entry, args.store)
        if args.command == "before":
            if not args.stage:
                raise Refusal("before needs --stage")
            return before(root, args.state, args.stage, args.hub)
        if args.command == "compare":
            if not args.hub:
                raise Refusal("compare needs --hub")
            return compare(root, args.state, args.hub, args.hub_moved_ok, args.everything)
        return apply(root, args.state, "new" if args.command == "put" else "saved", args.backup)
    except Refusal as refusal:
        say(f"refused: {refusal}")
        return 2
    except OSError as error:
        say(f"refused: {error}")
        return 2
    except KeyboardInterrupt:
        say("interrupted; run the same command again")
        return 3


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
