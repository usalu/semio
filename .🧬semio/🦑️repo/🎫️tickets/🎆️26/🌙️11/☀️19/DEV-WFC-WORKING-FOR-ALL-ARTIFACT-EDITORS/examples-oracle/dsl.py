"""Reader and printer of the `.dsl.semio` subset the bundled examples use, after the framework's own printing rules (standard library only)."""

import re

TOKEN = re.compile(r'"(?:\\.|[^"\\])*"|\[|\]|\{|\}|[^\s\[\]{}"=]+=?|=')
BARE = re.compile(r"[A-Za-z_][A-Za-z0-9_\-.]*$")


def text(value):
    if BARE.match(value) and value not in ("_", "true", "false", "null", "nan", "inf"):
        return value
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"') + '"'


def number(value):
    value = float(value)
    return str(int(value)) if value == int(value) else repr(value)


def scalar(token):
    if token == "_":
        return None
    if token in ("true", "false"):
        return token == "true"
    if token.startswith('"'):
        return re.sub(r"\\(.)", r"\1", token[1:-1])
    try:
        return int(token)
    except ValueError:
        pass
    try:
        return float(token)
    except ValueError:
        return token


class Reader:
    def __init__(self, source):
        lines = source.split("\n")
        assert lines[0].startswith("semio "), "preamble"
        self.tokens = TOKEN.findall("\n".join(lines[1:]))
        self.at = 0

    def peek(self):
        return self.tokens[self.at] if self.at < len(self.tokens) else None

    def take(self):
        token = self.tokens[self.at]
        self.at += 1
        return token

    def value(self):
        token = self.take()
        if token == "[":
            items = []
            while self.peek() != "]":
                items.append(self.value())
            self.take()
            return items
        if token == "{":
            return self.fields()
        return scalar(token)

    def fields(self):
        out = {}
        while self.peek() != "}":
            key = self.take()[:-1]
            out[key] = self.value()
        self.take()
        return out

    def keyed(self):
        out = {}
        while self.peek() and self.peek().endswith("=") and self.peek() != "=":
            key = self.take()[:-1]
            if self.peek().endswith("=") and self.peek() != "=":
                out[key] = self.keyed()
            else:
                out[key] = self.value()
        return out

    def document(self):
        out = {}
        while self.peek():
            token = self.take()
            if token.endswith("="):
                out[token[:-1]] = self.value()
                continue
            assert self.take() == "[", token
            columns = []
            while self.peek() != "]":
                name = self.take()
                columns.append(name.split(":")[0])
                if name.endswith(":"):
                    self.take()
            self.take()
            assert self.take() == "{", token
            rows = []
            while self.peek() != "}":
                row = {}
                for column in columns:
                    if column == "media" and self.peek() == "{":
                        self.take()
                        if self.peek() == "mesh":
                            self.take()
                            row[column] = self.keyed()["mesh"]
                            assert self.take() == "}"
                        else:
                            row[column] = self.fields()
                    else:
                        row[column] = self.value()
                rows.append(row)
            self.take()
            out[token] = rows
        return out


def read(path):
    return Reader(open(path, encoding="utf-8").read()).document()
