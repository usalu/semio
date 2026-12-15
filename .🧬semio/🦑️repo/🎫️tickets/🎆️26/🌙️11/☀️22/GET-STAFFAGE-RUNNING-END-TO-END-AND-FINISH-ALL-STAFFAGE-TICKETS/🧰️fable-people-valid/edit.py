"""✂️ Hand edits of an asset document in its own text: `Doc(path)` reads the file and knows the span of every value by its JSON path, so one value is replaced, one list item inserted or one key added while every other character of the file stays as it is (the files are written by hand and by several tools and do not survive a parse and a dump). `solid(scale, list, id)` gives the path of a volume solid and `shape(scale, view, id)` the path of a drawn shape; `save()` checks that the text still parses and that the file on disk is still the one that was read, then writes through a temporary file and a rename."""
import hashlib
import json
import os

WS = " \t\r\n"


def spans(text):
    out = {}

    def skip(i):
        while i < len(text) and text[i] in WS:
            i += 1
        return i

    def string(i):
        j = i + 1
        while text[j] != '"':
            j += 2 if text[j] == "\\" else 1
        return j + 1

    def value(i, path):
        i = skip(i)
        start = i
        c = text[i]
        if c == "{":
            i = skip(i + 1)
            if text[i] == "}":
                i += 1
            else:
                while True:
                    i = skip(i)
                    end = string(i)
                    key = json.loads(text[i:end])
                    i = skip(end)
                    assert text[i] == ":"
                    i = value(i + 1, path + (key,))
                    i = skip(i)
                    if text[i] == ",":
                        i += 1
                        continue
                    assert text[i] == "}"
                    i += 1
                    break
        elif c == "[":
            i = skip(i + 1)
            if text[i] == "]":
                i += 1
            else:
                n = 0
                while True:
                    i = value(i, path + (n,))
                    n += 1
                    i = skip(i)
                    if text[i] == ",":
                        i += 1
                        continue
                    assert text[i] == "]"
                    i += 1
                    break
        elif c == '"':
            i = string(i)
        else:
            while text[i] not in ",]}" + WS:
                i += 1
        out[path] = (start, i)
        return i

    value(0, ())
    return out


class Doc:
    def __init__(self, path):
        self.path = path
        self.text = open(path, encoding="utf8").read()
        self.digest = hashlib.sha256(self.text.encode()).hexdigest()
        self.reparse()
        self.log = []

    def reparse(self):
        self.data = json.loads(self.text)
        self.spans = spans(self.text)
        self.asset = self.data["asset"]

    def get(self, path):
        node = self.data
        for key in path:
            node = node[key]
        return node

    def depth(self, path):
        start = self.spans[path][0]
        line = self.text.rfind("\n", 0, start) + 1
        return len(self.text[line:start]) - len(self.text[line:start].lstrip(" "))

    def dump(self, value, indent):
        return json.dumps(value, indent=1, ensure_ascii=False).replace("\n", "\n" + " " * indent)

    def index(self, path, ident):
        for i, item in enumerate(self.get(path)):
            if item.get("id") == ident:
                return i
        raise KeyError(f"{ident} not in {path}")

    def solid(self, scale, kind, ident):
        base = ("asset", "volumes", str(scale), kind)
        return base + (self.index(base, ident),)

    def shape(self, scale, view, ident):
        base = ("asset", "representations", str(scale), "geometry", view)
        return base + (self.index(base, ident),)

    def has(self, path, ident):
        return any(item.get("id") == ident for item in self.get(path))

    def replace(self, path, value, note=""):
        start, end = self.spans[path]
        indent = self.depth(path[:-1]) + 1 if isinstance(path[-1], str) else self.depth(path)
        self.text = self.text[:start] + self.dump(value, indent) + self.text[end:]
        self.log.append(f"replace {'/'.join(map(str, path))} {note}")
        self.reparse()

    def set(self, path, key, value, note=""):
        """Sets a key of the object at `path`: replaced when present, else added as the last key."""
        if key in self.get(path):
            return self.replace(path + (key,), value, note)
        last = list(self.get(path).keys())[-1]
        end = self.spans[path + (last,)][1]
        indent = self.depth(path) + 1
        self.text = self.text[:end] + ",\n" + " " * indent + json.dumps(key, ensure_ascii=False) + ": " + self.dump(value, indent) + self.text[end:]
        self.log.append(f"set {'/'.join(map(str, path))}.{key} {note}")
        self.reparse()

    def drop(self, path, key, note=""):
        """Removes a key (not the first one) of the object at `path`."""
        keys = list(self.get(path).keys())
        k = keys.index(key)
        assert k > 0
        start = self.spans[path + (keys[k - 1],)][1]
        end = self.spans[path + (key,)][1]
        self.text = self.text[:start] + self.text[end:]
        self.log.append(f"drop {'/'.join(map(str, path))}.{key} {note}")
        self.reparse()

    def insert(self, path, value, note="", before=False):
        """Inserts `value` into the list that holds the item at `path`, after that item (or before it)."""
        start, end = self.spans[path]
        indent = self.depth(path)
        piece = self.dump(value, indent)
        if before:
            self.text = self.text[:start] + piece + ",\n" + " " * indent + self.text[start:]
        else:
            self.text = self.text[:end] + ",\n" + " " * indent + piece + self.text[end:]
        self.log.append(f"insert {'/'.join(map(str, path[:-1]))} {value.get('id', '')} {note}")
        self.reparse()

    def remove(self, path, note=""):
        """Removes the list item at `path` (not the only one of its list)."""
        items = self.get(path[:-1])
        assert len(items) > 1
        if path[-1] > 0:
            start, end = self.spans[path[:-1] + (path[-1] - 1,)][1], self.spans[path][1]
        else:
            start, end = self.spans[path][0], self.spans[path[:-1] + (1,)][0]
        self.log.append(f"remove {'/'.join(map(str, path[:-1]))} {items[path[-1]].get('id', '')} {note}")
        self.text = self.text[:start] + self.text[end:]
        self.reparse()

    def append(self, path, value, note=""):
        """Appends `value` to the list at `path` (which has items)."""
        self.insert(path + (len(self.get(path)) - 1,), value, note)

    def save(self):
        json.loads(self.text)
        now = hashlib.sha256(open(self.path, encoding="utf8").read().encode()).hexdigest()
        if now != self.digest:
            raise SystemExit(f"{self.path} changed on disk since it was read: nothing written, run again")
        tmp = self.path + ".fable-people-valid.tmp"
        with open(tmp, "w", encoding="utf8") as handle:
            handle.write(self.text)
        os.replace(tmp, self.path)
        self.digest = hashlib.sha256(self.text.encode()).hexdigest()
        for line in self.log:
            print(line)
        print(f"written {self.path} {self.digest[:16]}")

    def write(self, path):
        json.loads(self.text)
        with open(path, "w", encoding="utf8") as handle:
            handle.write(self.text)
