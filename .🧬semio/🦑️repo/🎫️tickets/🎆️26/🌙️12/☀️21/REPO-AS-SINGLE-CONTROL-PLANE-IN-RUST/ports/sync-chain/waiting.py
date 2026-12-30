"""🧳️ waiting.py [--list <kind>] [--under <path prefix>] [--json <file>] [--root <repository>]: what the changes of other machines that wait here would do to our files. Reads the saved state and the files, writes nothing but the file named by --json, asks neither the store nor the daemon.

Each waiting change is judged by three contents: the last common one (what this machine applied or published last), ours on disk now, theirs.
  same       ours is theirs already                              ist schon gleich
  untouched  ours is still the common one: theirs can come       hier unverändert: kann kommen
  new        we never had the path and have nothing there        neuer Pfad, hier nichts
  both       edited here and there: a person decides             hier und dort geändert: ein Mensch entscheidet
  deleted    we removed it, they changed it: a person decides    hier gelöscht, dort geändert: ein Mensch entscheidet
  unknown    ours differs and no common one is known             hier anders, gemeinsamer Stand unbekannt
  never      below .git: the new daemon drops it, the old does not   unter .git: der neue Daemon verwirft es, der alte nicht
  skipped    never read: .env files and secrets/                 nie gelesen: .env-Dateien und secrets/
"""
import argparse, collections, hashlib, json, mmap, os, stat, struct, sys, time

KINDS = ("same", "untouched", "new", "both", "deleted", "unknown", "never", "skipped")
PUT, DELETE, LINK = 1, 2, 3


class State:
    def __init__(self, file):
        self.handle = open(file, "rb")
        self.data = mmap.mmap(self.handle.fileno(), 0, access=mmap.ACCESS_READ)
        head = self.data[:96]
        if head[:8] != b"SEMIOSNP" or struct.unpack_from("<I", head, 8)[0] != 1:
            sys.exit(f"{file} is not a saved state of version 1")
        self.paths, self.files, self.count, parts = struct.unpack_from("<4I", head, 16)
        digest = hashlib.sha256()
        for at in range(96, len(self.data), 1 << 20):
            digest.update(self.data[at:at + (1 << 20)])
        if digest.digest() != head[40:72]:
            sys.exit(f"{file} is damaged or was replaced while it was read")
        self.at, start = {}, 96 + 32 * parts
        for index in range(parts):
            row = self.data[96 + 32 * index:128 + 32 * index]
            size = struct.unpack_from("<Q", row, 24)[0]
            self.at[row[:24].rstrip(b"\0").decode()] = (start, size)
            start += size
        self.origins = self.part("origins").decode().split("\n")

    def part(self, name):
        start, size = self.at[name]
        return self.data[start:start + size]

    def number(self, name, form, index):
        return struct.unpack_from("<" + form, self.data, self.at[name][0] + index * struct.calcsize(form))[0]

    def path(self, index):
        start = self.at["book.pages"][0] + int(self.number("book.starts", "d", index))
        return self.data[start:start + self.number("book.lengths", "H", index)].decode("utf-8")

    def targets(self, table):
        data, at, found = self.part(table + ".targets"), 0, {}
        while at < len(data):
            index, size = struct.unpack_from("<2I", data, at)
            found[index] = data[at + 8:at + 8 + size].decode("utf-8")
            at += 8 + size
        return found

    def content(self, table, index, target):
        flags = self.number(table + ".flags", "B", index)
        kind = flags >> 1 & 3
        if not flags & 1 or kind == DELETE:
            return None
        if kind == LINK:
            return ("link", target)
        start = self.at[table + ".sha"][0] + 32 * index
        return ("file", self.data[start:start + 32].hex(), int(self.number(table + ".bytes", "d", index)))


def on_disk(file, wanted):
    try:
        info = os.lstat(file)
    except (FileNotFoundError, NotADirectoryError):
        return None
    if stat.S_ISLNK(info.st_mode):
        return ("link", os.readlink(file))
    if not stat.S_ISREG(info.st_mode):
        return ("directory",)
    if info.st_size not in {row[2] for row in wanted if row and row[0] == "file"}:
        return ("file", None, info.st_size)
    digest = hashlib.sha256()
    with open(file, "rb") as handle:
        while chunk := handle.read(1 << 20):
            digest.update(chunk)
    return ("file", digest.hexdigest(), info.st_size)


def judge(common, ours, theirs):
    if ours == theirs:
        return "same"
    if common is None:
        return "new" if ours is None else "unknown"
    if ours == common:
        return "untouched"
    return "deleted" if ours is None else "both"


def forbidden(path):
    parts = path.split("/")
    return "secrets" in parts or any(part == ".env" or part.startswith(".env.") for part in parts)


def read(root, under=""):
    state = State(os.path.join(root, ".cache", "f", "state.ckp"))
    links, coming = state.targets("files"), state.targets("queue")
    for position in range(state.count):
        index = state.number("queue.ids", "i", position)
        path = state.path(index)
        if not path.startswith(under):
            continue
        common = state.content("files", index, links.get(index))
        theirs = state.content("queue", position, coming.get(position, coming.get(index)))
        kind = "never" if ".git" in path.split("/") else "skipped" if forbidden(path) else judge(common, on_disk(os.path.join(root, *path.split("/")), (common, theirs)), theirs)
        yield {"path": path, "kind": kind, "theirs": "delete" if theirs is None else theirs[0], "origin": state.origins[state.number("queue.origin", "H", position)], "atMs": int(state.number("queue.ms", "d", position))}


def main():
    here = os.path.abspath(__file__).split("/.🧬semio/")[0]
    options = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    options.add_argument("--list", choices=KINDS)
    options.add_argument("--under", default="")
    options.add_argument("--json")
    options.add_argument("--root", default=here)
    given = options.parse_args()
    file = os.path.join(given.root, ".cache", "f", "state.ckp")
    rows = sorted(read(given.root, given.under), key=lambda row: row["path"])
    if given.json:
        with open(given.json, "w", encoding="utf-8") as out:
            json.dump({"version": 1, "stateMs": int(os.path.getmtime(file) * 1000), "rows": rows}, out, ensure_ascii=False)
    print(f"state of {time.strftime('%d %b %H:%M', time.localtime(os.path.getmtime(file)))}, {len(rows)} waiting changes / wartende Änderungen")
    for kind in KINDS:
        found = [row for row in rows if row["kind"] == kind]
        print(f"  {kind:10} {len(found):6}   deletes / Löschungen {sum(row['theirs'] == 'delete' for row in found)}")
    for row in rows:
        if row["kind"] == given.list:
            print(f"{time.strftime('%d %b %H:%M', time.localtime(row['atMs'] / 1000))}  {row['origin']:10} {row['theirs']:6} {row['path']}")


if __name__ == "__main__":
    main()
