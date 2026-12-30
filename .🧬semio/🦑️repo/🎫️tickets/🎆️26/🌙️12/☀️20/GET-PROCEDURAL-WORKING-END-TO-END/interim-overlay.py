"""🪟️ Applies ticket fix scripts to a capture in memory (reads fall through to the capture, writes stay in the overlay) and prints, per script,
the files it changes and any anchor it misses. `python3 interim-overlay.py <capture> <out.json> <script>...` writes nothing but <out.json>."""
import builtins, io, json, os, pathlib, sys, runpy

capture, out, scripts = sys.argv[1], sys.argv[2], sys.argv[3:]
ticket = os.path.dirname(os.path.abspath(__file__))
home = os.path.expanduser("~")
virtual = "/virtual7bc"
trees = [virtual, os.path.join(home, ".l/3f08/release27"), os.path.join(home, ".l/3f08/import27")]
overlay, report = {}, {}
real_open, real_exists, real_isfile = builtins.open, os.path.exists, os.path.isfile


def relative(path):
    path = os.path.normpath(str(path))
    for tree in trees:
        if path == tree or path.startswith(tree + "/"):
            return path[len(tree) + 1:]
    return None


class Sink(io.StringIO):
    def __init__(self, key, text=""):
        super().__init__()
        self.key = key
        self.write(text)

    def close(self):
        overlay[self.key] = self.getvalue()
        super().close()


def fake_open(file, mode="r", *args, **kwargs):
    key = relative(file) if isinstance(file, (str, os.PathLike)) else None
    if key is None:
        return real_open(file, mode, *args, **kwargs)
    if "w" in mode or "a" in mode:
        return Sink(key, overlay.get(key, "") if "a" in mode else "")
    if key in overlay:
        data = overlay[key]
        return io.BytesIO(data.encode()) if "b" in mode else io.StringIO(data)
    return real_open(os.path.join(capture, key), mode, *args, **kwargs)


def present(path, file_only):
    key = relative(path)
    if key is None:
        return (real_isfile if file_only else real_exists)(path)
    return key in overlay or (real_isfile if file_only else real_exists)(os.path.join(capture, key))


builtins.open = io.open = fake_open
os.path.exists = lambda path: present(path, False)
os.path.isfile = lambda path: present(path, True)
pathlib.Path.open = lambda self, mode="r", *args, **kwargs: fake_open(str(self), mode, *args, **kwargs)
pathlib.Path.read_text = lambda self, *args, **kwargs: fake_open(str(self), "r", encoding="utf-8").read()
pathlib.Path.read_bytes = lambda self: fake_open(str(self), "rb").read()


def write_text(self, text, *args, **kwargs):
    key = relative(str(self))
    if key is None:
        raise RuntimeError(f"write outside the overlay: {self}")
    overlay[key] = text
    return len(text)


pathlib.Path.write_text = write_text
pathlib.Path.exists = lambda self: present(str(self), False)
pathlib.Path.is_file = lambda self: present(str(self), True)
pathlib.Path.mkdir = lambda self, *args, **kwargs: None
os.makedirs = lambda *args, **kwargs: None
for script in scripts:
    name, *extra = script.split(":")
    before = dict(overlay)
    sys.argv = [os.path.join(ticket, name), virtual]
    captured, stdout = io.StringIO(), sys.stdout
    sys.stdout = captured
    try:
        runpy.run_path(os.path.join(ticket, name), run_name="__main__")
        status = "ok"
    except SystemExit as error:
        status = "ok" if error.code in (None, 0) else f"refused: {str(error.code)[:400]}"
    except Exception as error:
        status = f"{type(error).__name__}: {str(error)[:400]}"
    finally:
        sys.stdout = stdout
    changed = sorted(key for key, text in overlay.items() if before.get(key) != text)
    report[name] = {"status": status, "files": changed, "said": captured.getvalue()[-600:]}
    print(f"{name}: {status[:200]}; {len(changed)} file(s)")
json.dump({"scripts": report, "files": overlay}, real_open(out, "w", encoding="utf-8"), ensure_ascii=False)
