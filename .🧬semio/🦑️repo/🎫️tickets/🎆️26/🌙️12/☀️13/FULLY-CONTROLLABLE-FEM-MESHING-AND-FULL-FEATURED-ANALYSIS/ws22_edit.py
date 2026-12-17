import io
class Edit:
    def __init__(self, path):
        self.path = path
        raw = io.open(path, encoding="utf-8", newline="").read()
        self.crlf = "\r\n" in raw
        self.s = raw.replace("\r\n", "\n")
    def sub(self, a, b, count=1):
        assert self.s.count(a) == count, (self.path, self.s.count(a), a[:100])
        self.s = self.s.replace(a, b)
    def save(self):
        out = self.s.replace("\n", "\r\n") if self.crlf else self.s
        io.open(self.path, "w", encoding="utf-8", newline="").write(out)
