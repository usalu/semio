#!/usr/bin/env python3
"""🧹️ clear-finished-builds.py: makes room on a Mac whose sync is paused. Started by the person at that Mac, never from afar.

EN. It looks at four build stores of the repository, all of which a build can make anew: products, nx, diagnostics and rust (`.cache/b/p`, `n`, `o`, `r`). Without `--clear` it only shows. With `--clear` it shows first and then asks, only at a terminal and never through a pipe, since a person has to decide; nothing goes before you have typed the word. A store goes whole or not at all. It stays when a program has anything open in it, when a build has booked it, when something in it was written in the last 30 minutes, when its disk image is attached or any disk image lies in it, when it holds data of the fleet, when it or a folder above it is a link, when something cannot be read, or when a file lies in it that looks like somebody's own work; that file is named. It also shows where else the room is, above all the build folders of further copies of the repository; of those it takes nothing. It ends no program, starts nothing anew, and never touches your files, the sync, `.cache/f` or any other folder. You may stop it at any moment (ctrl+c): a store is first given another name, `.cache/b/cleared-…`, so no build takes a half deleted one for whole; the next start finishes the rest. What went stands afterwards in a list in your home folder.

DE. Es sieht sich vier Bauspeicher des Repositorys an, die ein Bau alle neu erzeugen kann: products, nx, diagnostics und rust. Ohne `--clear` zeigt es nur. Mit `--clear` zeigt es zuerst und fragt dann, nur an einem Terminal und nie durch eine Umleitung, weil ein Mensch entscheiden muss; nichts geht, bevor du das Wort getippt hast. Ein Speicher geht ganz oder gar nicht. Er bleibt, wenn ein Programm etwas darin offen hat, wenn ein Bau ihn belegt hat, wenn in den letzten 30 Minuten etwas darin geschrieben wurde, wenn sein Plattenabbild eingehängt ist oder irgendein Plattenabbild darin liegt, wenn er Daten der Flotte enthält, wenn er oder ein Ordner darüber eine Verknüpfung ist, wenn etwas nicht lesbar ist, oder wenn eine Datei darin nach jemandes eigener Arbeit aussieht; diese Datei wird genannt. Es zeigt auch, wo der Platz sonst liegt, vor allem die Bauordner weiterer Kopien des Repositorys; davon nimmt es nichts. Es beendet kein Programm, startet nichts neu und rührt deine Dateien, den Abgleich, `.cache/f` und alle anderen Ordner nie an. Du kannst es jederzeit anhalten (ctrl+c): Ein Speicher bekommt zuerst einen anderen Namen, `.cache/b/cleared-…`, damit kein Bau einen halb gelöschten für ganz hält; der nächste Start räumt den Rest weg. Was gegangen ist, steht danach in einer Liste in deinem Benutzerordner.

Usage / Aufruf: python3 clear-finished-builds.py [<repository folder / Ordner des Repositorys>] [--clear] [--language=en|de]"""
import fcntl
import hashlib
import json
import os
import plistlib
import re
import stat
import subprocess
import sys
import time
import unicodedata

STORES = (("products", "p"), ("nx", "n"), ("diagnostics", "o"), ("rust", "r"))
QUIET, TICKET, PREFIX = 1800, 600, "cleared-"
OWN = {".rs", ".ts", ".tsx", ".mts", ".cts", ".py", ".swift", ".cs", ".wit", ".sql", ".md", ".mdx", ".toml", ".yaml", ".yml", ".sh", ".ps1", ".css", ".html", ".txt", ".rtf", ".csv", ".tsv", ".ipynb", ".pdf", ".docx", ".xlsx", ".pptx", ".pages", ".numbers", ".key", ".odt", ".dwg", ".dxf", ".3dm", ".ifc", ".blend", ".psd", ".ai", ".indd", ".sketch", ".heic", ".jpg", ".jpeg", ".mov", ".mp4", ".patch", ".diff", ".js", ".jsx", ".mjs", ".wgsl", ".glsl", ".c", ".h", ".cpp", ".java", ".kt", ".go", ".step", ".stp", ".glb", ".gltf", ".stl", ".obj", ".png", ".svg", ".zip", ".sqlite"}
IMAGES = (".dmg", ".sparseimage", ".sparsebundle", ".asif", ".iso", ".img")
LOCKED = stat.UF_IMMUTABLE | stat.UF_APPEND | stat.SF_IMMUTABLE | stat.SF_APPEND
MADE = re.compile(r"(^|/)(registry|node_modules|\.fingerprint|incremental|build/[^/]+/out|git/(checkouts|db)|toolchains|site-packages)(/|$)")
WORD = {"en": "clear", "de": "räumen"}
LANGUAGE = next((a[11:] for a in sys.argv if a.startswith("--language=")), None)


def say(en, de):
    print(en if LANGUAGE == "en" else de if LANGUAGE == "de" else f"{en}\n{de}", flush=True)


def gib(size):
    return f"{size / 2**30:.1f} GiB" if size >= 2**30 // 10 else f"{size / 2**20:.0f} MiB"


def run(*command, seconds=60):
    try:
        done = subprocess.run(command, capture_output=True, timeout=seconds)
    except (OSError, subprocess.TimeoutExpired):
        return None
    return done.returncode, done.stdout


def below(path, root):
    return path == root or path.startswith(root + "/")


def spelled(path):
    """🔤️ The path as it is written on the disk (`F_GETPATH`), whatever capitals or composed letters were typed; None when it cannot be had."""
    try:
        folder = os.open(path, os.O_RDONLY)
        try:
            return os.fsdecode(fcntl.fcntl(folder, getattr(fcntl, "F_GETPATH", 50), b"\0" * 1024).split(b"\0", 1)[0]) or None
        finally:
            os.close(folder)
    except OSError:
        return None


def open_files():
    """👀️ Every open file and working folder this account can see, as (program number, program, path), letters that `lsof` writes as `\\x..` read back; None when the list cannot be had."""
    done = run("/usr/sbin/lsof", "-n", "-P", "-Fpcfn", seconds=90)
    if done is None or done[0] not in (0, 1) or not done[1]:
        return None
    rows, pid, name = [], 0, ""
    for line in done[1].decode("utf8", "surrogateescape").split("\n"):
        if line[:1] == "p":
            pid = int(line[1:])
        elif line[:1] == "c":
            name = line[1:]
        elif line[:1] == "n" and line[1:2] == "/" and pid != os.getpid():
            path = line[1:]
            plain = os.fsdecode(re.sub(rb"\\x([0-9a-fA-F]{2})", lambda m: bytes([int(m.group(1), 16)]), os.fsencode(path)))
            rows.extend((pid, name, each) for each in {path, plain})
    return rows or None


def attached():
    """💿️ Paths of attached disk images and of mounted volumes; None when either list cannot be had."""
    info, mounts = run("/usr/bin/hdiutil", "info", "-plist"), run("/sbin/mount")
    if info is None or info[0] != 0 or mounts is None or mounts[0] != 0:
        return None
    try:
        images = [str(row["image-path"]) for row in plistlib.loads(info[1])["images"]]
    except (ValueError, KeyError, TypeError, plistlib.InvalidFileException):
        return None
    volumes = re.findall(r" on (/.*?) \(", mounts[1].decode("utf8", "surrogateescape"))
    return images + volumes


def content(path):
    """📄️ The bytes of a file, none when it is not there."""
    try:
        with open(path, "rb") as file:
            return file.read()
    except FileNotFoundError:
        return b""


def booked(root, names, rows):
    """🎟️ Whether a live build has booked the store under one of its names: a lease file that names it (in the database, its `-wal` or `-journal`, or by the checksum it is called by) is held open, or its queue has a fresh ticket. None when a lease folder cannot be read."""
    held = {path for _, _, path in rows}
    called = {hashlib.sha256(b"native-fixed-image:" + os.fsencode(name)).hexdigest() + ".sqlite" for name in names}
    named = re.compile(b"(?:" + b"|".join(re.escape(os.fsencode(name)) for name in names) + rb")(?![\w.-])", re.I)
    for folder in (os.path.join(root, ".cache", "b", "c"), os.path.join(root, ".cache", "b", "l", "m", "data")):
        if not os.path.isdir(folder):
            if folder.endswith("data") and os.path.exists(os.path.join(root, ".cache", "b", "l", "image.json")):
                return None
            continue
        try:
            for name in os.listdir(folder):
                if not name.endswith(".sqlite"):
                    continue
                path = os.path.join(folder, name)
                if name not in called and not any(named.search(content(path + end)) for end in ("", "-wal", "-journal")):
                    continue
                if {path, path + "-wal", path + "-shm", path + "-journal"} & held:
                    return True
                queue = path[:-7] + ".queue"
                if os.path.isdir(queue) and any(time.time() - os.lstat(os.path.join(queue, t)).st_mtime < TICKET for t in os.listdir(queue)):
                    return True
        except OSError:
            return None
    return False


def sealed(path, row):
    """🔏️ Whether a file belongs to a sealed copy the cache made itself: below `sealed/<16 hex digits>/`, write protected, and not written after the seal of that copy."""
    found = re.match(r"(.*/sealed/[0-9a-f]{16})/", path)
    try:
        return bool(found) and not row.st_mode & 0o222 and row.st_mtime <= os.lstat(found.group(1) + "/sealed.json").st_mtime + 1
    except OSError:
        return False


class Known:
    """📇️ The files of the repository by name and size, to tell a copied source from somebody's own text."""

    def __init__(self, root):
        self.root, self.names, self.sums = root, None, {}

    def same(self, path, size):
        if self.names is None:
            self.names = {}
            done = run("/usr/bin/git", "--no-optional-locks", "-C", self.root, "ls-files", "-z", seconds=120)
            for name in (done[1].decode("utf8", "surrogateescape").split("\0") if done and done[0] == 0 else []):
                self.names.setdefault(os.path.basename(name), []).append(name)
        name = os.path.basename(path)
        found = self.names.get(name)
        if found is None:
            return False
        if isinstance(found, list):
            sizes = {}
            for other in found:
                try:
                    sizes.setdefault(os.path.getsize(os.path.join(self.root, other)), []).append(os.path.join(self.root, other))
                except OSError:
                    pass
            found = self.names[name] = sizes
        if not found.get(size):
            return False
        wanted = digest(path)
        for other in found[size]:
            try:
                if self.sums.get(other) is None:
                    self.sums[other] = digest(other)
                if self.sums[other] == wanted:
                    return True
            except OSError:
                pass
        return False


def digest(path):
    result = hashlib.sha256()
    with open(path, "rb") as file:
        for part in iter(lambda: file.read(1 << 20), b""):
            result.update(part)
    return result.hexdigest()


def look(store, known, since=None):
    """📏️ Size, newest writing (of files and of folders, which change whenever something in them comes or goes), number of files, files that look like somebody's own work or were locked by somebody, and disk images with their size, whose inside nobody has looked at. In the rest of an earlier run, which was judged before it was moved aside at `since`, only what came in afterwards counts as own work, since the signs of sealed copies may be gone already. Links are never followed, another volume is never entered."""
    size = files = 0
    own, images, device, unread, newest = [], [], os.lstat(store).st_dev, [], os.lstat(store).st_mtime
    for folder, folders, names in os.walk(store, followlinks=False, onerror=lambda error: unread.append(error)):
        folders[:] = [d for d in folders if not os.path.islink(os.path.join(folder, d))]
        for name in folders + names:
            path = os.path.join(folder, name)
            try:
                row = os.lstat(path)
                if row.st_dev != device:
                    return None
                newest = max(newest, row.st_mtime)
                if name.lower().endswith(IMAGES) and not stat.S_ISLNK(row.st_mode) and not (name.lower().endswith((".iso", ".img")) and MADE.search(path[len(store) + 1:])):
                    images.append((path, row.st_blocks * 512 if stat.S_ISREG(row.st_mode) else weigh(path, time.time() + 60)))
                if getattr(row, "st_flags", 0) & LOCKED:
                    own.append(path)
                    continue
                if stat.S_ISDIR(row.st_mode):
                    continue
                size, files = size + row.st_blocks * 512, files + 1
                if stat.S_ISREG(row.st_mode) and os.path.splitext(name)[1].lower() in OWN and row.st_size and (since is None or max(row.st_mtime, row.st_ctime) > since) and not MADE.search(path[len(store) + 1:]) and not sealed(path, row) and not known.same(path, row.st_size):
                    own.append(path)
            except OSError:
                return None
    return None if unread else (size, newest, files, own, images)


def why_not(root, store, rows, images, before=None):
    """🛑️ The reason a store stays, or None: link, unreadable lists, open files, a booking, an attached image. `before` is the name it had until it was moved aside: bookings still name that one."""
    if os.path.realpath(store) != store or os.path.islink(store):
        return "it is a link or lies behind one", "er ist eine Verknüpfung oder liegt hinter einer"
    if rows is None or images is None:
        return "the lists of open files and disk images cannot be read", "die Listen der offenen Dateien und Plattenabbilder sind nicht lesbar"
    if os.path.lexists(os.path.join(store, "m", "fleet")) or os.path.lexists(os.path.join(store, "fleet")):
        return "it holds data of the fleet (shared cache), which no build makes anew", "er enthält Daten der Flotte (gemeinsamer Cache), die kein Bau neu erzeugt"
    if any(below(os.path.realpath(path), store) or below(path, store) for path in images):
        return "its disk image is attached", "sein Plattenabbild ist eingehängt"
    users = sorted({f"{name} ({pid})" for pid, name, path in rows if below(path, store)})
    if users:
        return "in use by " + ", ".join(users[:6]), "in Gebrauch durch " + ", ".join(users[:6])
    lease = booked(root, [store] + ([before] if before else []), rows)
    if lease is None:
        return "the bookings of the builds cannot be read", "die Belegungen der Bauten sind nicht lesbar"
    return ("a build has booked it", "ein Bau hat ihn belegt") if lease else None


def weigh(path, until):
    """⚖️ The room a folder or file takes on its own volume, links not followed; None when it cannot be told before `until`."""
    if time.time() >= until:
        return None
    done = run("/usr/bin/du", "-skxP", path, seconds=max(1, min(60, until - time.time())))
    try:
        return int(done[1].split()[0]) * 1024
    except (TypeError, ValueError, IndexError):
        return None


def left(root, going):
    """🗺️ What this program never takes, with its room, largest first: the other build stores, the build folders of every copy of the repository with the folder it belongs to, and attached disk images elsewhere. Only shown."""
    base, lanes, rows = os.path.join(root, ".cache", "b"), os.path.expanduser("~/.l"), []
    taken, until = {row[0] for row in going}, time.time() + 180
    say("Measuring where else the room is, three minutes at most.", "Ich messe, wo der Platz sonst liegt, höchstens drei Minuten.")
    for name in sorted(os.listdir(base)):
        path = os.path.join(base, name)
        if path not in taken and os.path.isdir(path) and not os.path.islink(path):
            rows.append((weigh(path, until), path, "build store of this repository", "Bauspeicher dieses Repositorys"))
    for name in sorted(os.listdir(lanes)) if os.path.isdir(lanes) else []:
        path = os.path.join(lanes, name)
        if not re.fullmatch(r"[0-9a-f]{4}", name) or os.path.islink(path) or not os.path.isdir(path):
            continue
        try:
            with open(path + ".checkout", encoding="utf8") as file:
                owner = str(json.load(file)["root"])
        except (OSError, ValueError, KeyError, TypeError):
            owner = None
        if owner == root:
            rows.append((weigh(path, until), path, "build folder of this repository", "Bauordner dieses Repositorys"))
        elif owner is None:
            rows.append((weigh(path, until), path, "build folder of another copy of the repository, folder not known", "Bauordner einer anderen Kopie des Repositorys, Ordner nicht bekannt"))
        elif os.path.isdir(owner):
            rows.append((weigh(path, until), path, f"build folder of ANOTHER COPY of the repository: {owner}. Do you still need that copy?", f"Bauordner einer ANDEREN KOPIE des Repositorys: {owner}. Brauchst du diese Kopie noch?"))
        else:
            rows.append((weigh(path, until), path, f"build folder of a copy that is gone: {owner}", f"Bauordner einer Kopie, die es nicht mehr gibt: {owner}"))
    for path in sorted(set(attached() or [])):
        if os.path.isfile(path) and not path.startswith(("/System/", "/Library/")) and not below(path, base) and not below(path, lanes):
            rows.append((weigh(path, until), path, "attached disk image", "eingehängtes Plattenabbild"))
    rows = sorted((row for row in rows if row[0] is None or row[0] >= 100 * 2**20), key=lambda row: -(row[0] or 0))
    if rows:
        say("Where else the room is. This program never takes these, they are only shown:", "Wo der Platz sonst liegt. Dieses Programm nimmt nichts davon, es zeigt es nur:")
    for size, path, en, de in rows:
        say(f"  {gib(size) if size else 'not measured':>12}  {path}  ({en})", f"  {gib(size) if size else 'nicht gemessen':>14}  {path}  ({de})")


def remove(folder):
    """🗑️ Deletes a folder that was moved aside, from the inside out, without following a link; write protected folders in it are opened first. What cannot be deleted stays, and the rest goes on. The freed bytes, how many things stayed, and the first failure."""
    freed, failed, first = 0, 0, None
    for inside, folders, _ in os.walk(folder, followlinks=False):
        for path in [inside] if inside == folder else []:
            os.chmod(path, 0o700)
        for name in folders:
            path = os.path.join(inside, name)
            try:
                if stat.S_ISDIR(os.lstat(path).st_mode):
                    os.chmod(path, 0o700, follow_symlinks=False)
            except OSError:
                pass
    for inside, folders, names in os.walk(folder, topdown=False, followlinks=False):
        for name in names + folders:
            path = os.path.join(inside, name)
            try:
                row = os.lstat(path)
                if stat.S_ISDIR(row.st_mode):
                    os.rmdir(path)
                else:
                    os.unlink(path)
                    freed += row.st_blocks * 512 if row.st_nlink == 1 else 0
            except OSError as error:
                failed, first = failed + 1, first or error
    try:
        os.rmdir(folder)
    except OSError as error:
        failed, first = failed + 1, first or error
    return freed, failed, first


class Record:
    """🧾️ The list in the home folder of what went. When it cannot be written, on a full disk for example, its lines are printed instead and the work goes on."""

    def __init__(self):
        self.path, self.file = os.path.expanduser(f"~/semio-cleared-{time.strftime('%Y-%m-%d-%H%M%S')}.txt"), None
        try:
            self.file = open(self.path, "x", encoding="utf8", errors="surrogateescape")
        except OSError as error:
            self.lost(error)

    def lost(self, error):
        self.file, self.path = None, None
        say(f"The list in your home folder cannot be written ({error.strerror}); it is printed here instead.", f"Die Liste in deinem Benutzerordner lässt sich nicht schreiben ({error.strerror}); sie steht stattdessen hier.")

    def note(self, *cells):
        line = "\t".join((time.strftime("%d.%m.%Y %H:%M:%S"),) + cells)
        if self.file:
            try:
                self.file.write(line + "\n")
                self.file.flush()
                return
            except OSError as error:
                self.lost(error)
        print(line, flush=True)


def clear(root, known, record, store, aside, size, newest):
    """🧹️ Moves one store aside, looks again, and deletes it, or puts it back when a program or a build came in between. The freed bytes."""
    since = None if aside != store else int(os.path.basename(store).split("-")[1])
    reason = why_not(root, store, open_files(), attached())
    seen = None if reason else look(store, known, since)
    if reason or not seen or seen[3] or seen[4] or newest is not None and (seen[1] != newest or time.time() - seen[1] < QUIET):
        reason = reason or ("it has changed meanwhile", "er hat sich inzwischen verändert")
        say(f"  stays  {store}: {reason[0]}", f"  bleibt {store}: {reason[1]}")
        return 0
    if aside != store:
        os.rename(store, aside)
        record.note(store, gib(size), f"{seen[2]} files")
        again = why_not(root, aside, open_files(), attached(), store)
        if os.path.lexists(store):
            say(f"  left   {aside}: a build has begun a new store beside it; the next start looks at it again", f"  liegt  {aside}: ein Bau hat daneben einen neuen Speicher begonnen; der nächste Start sieht ihn sich wieder an")
            return 0
        if again:
            os.rename(aside, store)
            record.note(store, "put back: " + again[0])
            say(f"  stays  {store}: put back, {again[0]}", f"  bleibt {store}: zurückgelegt, {again[1]}")
            return 0
    freed, failed, first = remove(aside)
    if failed:
        record.note(store, f"{failed} left in {aside}: {first}")
        say(f"  left   {failed} things in {aside} could not be deleted ({first}); the next start tries again", f"  liegt  {failed} Dinge in {aside} ließen sich nicht löschen ({first}); der nächste Start versucht es wieder")
    else:
        record.note(store, "gone")
        say(f"  gone   {store}", f"  weg    {store}")
    return freed


def main():
    words = [a for a in sys.argv[1:] if not a.startswith("--")]
    root = os.path.realpath(os.path.expanduser(words[0] if words else "~/Documents/semio"))
    root = spelled(root) or root
    base = os.path.join(root, ".cache", "b")
    if LANGUAGE not in (None, "en", "de") or any(a.startswith("--") and a != "--clear" and not a.startswith("--language=") for a in sys.argv[1:]):
        say("Unknown option. Usage: clear-finished-builds.py [folder] [--clear] [--language=en|de]", "Unbekannte Option. Aufruf: clear-finished-builds.py [Ordner] [--clear] [--language=en|de]")
        return 2
    if not os.path.isdir(os.path.join(root, ".git")) or not os.path.isdir(base) or os.path.realpath(base) != base:
        say(f"{root} is not the repository, or its build folder is a link. Nothing done.", f"{root} ist nicht das Repository, oder sein Bauordner ist eine Verknüpfung. Nichts getan.")
        return 2
    say("Looking; this can take a few minutes.", "Ich sehe nach; das kann einige Minuten dauern.")
    known, rows, images, going = Known(root), open_files(), attached(), []
    rest = [os.path.join(base, n) for n in sorted(os.listdir(base)) if re.fullmatch(PREFIX + r"\d+-(products|nx|diagnostics|rust)", n) and os.path.isdir(os.path.join(base, n)) and not os.path.islink(os.path.join(base, n))]
    for path in rest:
        reason, seen = why_not(root, path, rows, images), look(path, known, int(os.path.basename(path).split("-")[1]))
        if reason or not seen or seen[3] or seen[4]:
            reason = reason or ("something in it came later, or cannot be read", "etwas darin kam später dazu oder ist nicht lesbar")
            say(f"  stays  rest of an earlier run {os.path.basename(path)}: {reason[0]}", f"  bleibt Rest eines früheren Laufs {os.path.basename(path)}: {reason[1]}")
            for each in (seen[3] + [row[0] for row in seen[4]])[:20] if seen else []:
                print(f"         {each}", flush=True)
        else:
            going.append((path, path, seen[0], None))
            say(f"  CAN GO rest of an earlier run {os.path.basename(path)}, {gib(seen[0])}", f"  KANN WEG Rest eines früheren Laufs {os.path.basename(path)}, {gib(seen[0])}")
    for title, name in STORES:
        store = os.path.join(base, name)
        if not os.path.lexists(store):
            continue
        reason = why_not(root, store, rows, images)
        seen = None if reason else look(store, known)
        facts = f"{title} (.cache/b/{name})" + (f", {gib(seen[0])}, {seen[2]} files" if seen else "")
        when = time.strftime("%d.%m.%Y %H:%M", time.localtime(seen[1])) if seen and seen[1] else "-"
        if not reason and not seen:
            reason = ("something in it cannot be read, changes right now or lies on another volume", "etwas darin ist nicht lesbar, ändert sich gerade oder liegt auf einem anderen Volume")
        if not reason and seen[3]:
            reason = (f"{len(seen[3])} files in it look like somebody's own work", f"{len(seen[3])} Dateien darin sehen nach eigener Arbeit aus")
        if not reason and seen[4]:
            reason = (f"{len(seen[4])} disk images lie in it; nobody has looked at what is inside", f"{len(seen[4])} Plattenabbilder liegen darin; was in ihnen ist, hat niemand angesehen")
        if not reason and time.time() - seen[1] < QUIET:
            reason = ("something in it was written in the last 30 minutes", "darin wurde in den letzten 30 Minuten geschrieben")
        if not reason and not seen[2]:
            continue
        if reason:
            say(f"  stays  {facts}, last written {when}: {reason[0]}", f"  bleibt {facts}, zuletzt geschrieben {when}: {reason[1]}")
        else:
            going.append((store, os.path.join(base, f"{PREFIX}{int(time.time())}-{title}"), seen[0], seen[1]))
            say(f"  CAN GO {facts}, last written {when}", f"  KANN WEG {facts}, zuletzt geschrieben {when}")
        for path in (seen[3][:20] if seen else []):
            print(f"         {path}", flush=True)
        for path, size in (seen[4][:20] if seen else []):
            print(f"         {gib(size) if size is not None else '?'}  {path}", flush=True)
    try:
        left(root, going)
    except OSError as error:
        say(f"Where else the room is cannot be told ({error}).", f"Wo der Platz sonst liegt, lässt sich nicht sagen ({error}).")
    total = sum(row[2] for row in going)
    if not going:
        say("Nothing can go now. Nothing was changed.", "Jetzt kann nichts weg. Nichts wurde verändert.")
        return 0
    if "--clear" not in sys.argv:
        say(f"Together {gib(total)}. This was only a look, nothing was changed. To clear, start it again with --clear.", f"Zusammen {gib(total)}. Das war nur ein Blick, nichts wurde verändert. Zum Räumen mit --clear neu starten.")
        return 0
    if not (sys.stdin and sys.stdin.isatty() and sys.stdout.isatty()):
        say(f"Together {gib(total)}. --clear works only for a person at a terminal. This was only a look, nothing was changed.", f"Zusammen {gib(total)}. --clear geht nur für einen Menschen an einem Terminal. Das war nur ein Blick, nichts wurde verändert.")
        return 0
    say(f"Together {gib(total)}. The next build takes longer, because it makes these anew. Type {WORD[LANGUAGE or 'en']} to clear them, anything else to leave them.", f"Zusammen {gib(total)}. Der nächste Bau dauert länger, weil er sie neu erzeugt. Tippe {WORD[LANGUAGE or 'de']}, um sie zu räumen, etwas anderes, um sie zu behalten.")
    try:
        answer = unicodedata.normalize("NFC", input("> ")).strip().lower()
    except (EOFError, ValueError):
        answer = ""
    if answer not in ((WORD[LANGUAGE],) if LANGUAGE else tuple(WORD.values())):
        say("Nothing was changed.", "Nichts wurde verändert.")
        return 0
    record, freed = Record(), 0
    for row in going:
        try:
            freed += clear(root, known, record, *row)
        except OSError as error:
            say(f"  stays  {row[0]}: {error}; what was moved aside is finished by the next start", f"  bleibt {row[0]}: {error}; was schon beiseite liegt, räumt der nächste Start")
    say(f"Freed about {gib(freed)}." + (f" The list: {record.path}" if record.path else ""), f"Etwa {gib(freed)} frei gemacht." + (f" Die Liste: {record.path}" if record.path else ""))
    return 0


if __name__ == "__main__":
    sys.stdout.reconfigure(errors="backslashreplace")
    try:
        sys.exit(main())
    except KeyboardInterrupt:
        say("\nStopped. What is left of a store lies in .cache/b/cleared-…; the next start finishes it.", "\nAngehalten. Der Rest eines Speichers liegt in .cache/b/cleared-…; der nächste Start räumt ihn weg.")
        sys.exit(130)
