"""🤝️ Resolves candidate 2's overlaps with the 14:2x hub interface sync into `~/raster-integrated/resolved`, from current live
each time: long lines are merged word by word; where the sync rebuilt an element the sync's markup stays and only the
candidate's elevation removal is applied to it. Fails loudly when a hunk no longer looks as expected."""
import pathlib, re, shutil, subprocess, sys, tempfile
import land

OUT = land.pathlib.Path.home() / "raster-integrated" / "resolved"
ELEMENTS = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"


def words(live, old, new, scratch):
    for label, content in (("live", live), ("base", old), ("new", new)):
        tokens = re.findall(r"\n|[ \t]+|[,{}()\[\];]|[^\s,{}()\[\];]+", content)
        (scratch / label).write_text("".join(token.replace("\\", "\\\\").replace("\n", "\\n") + "\n" for token in tokens))
    result = subprocess.run(["git", "merge-file", "-p", "-q", str(scratch / "live"), str(scratch / "base"), str(scratch / "new")], capture_output=True, text=True)
    assert result.returncode == 0, f"{result.returncode} word-level overlap(s)"
    return "".join(re.sub(r"\\(.)", lambda found: "\n" if found.group(1) == "n" else found.group(1), line) for line in result.stdout.split("\n"))


def once(text, old, new):
    assert text.count(old) == 1, (old, text.count(old))
    return text.replace(old, new)


base, new = land.trees("candidate2-2026-12-27")
shutil.rmtree(OUT, ignore_errors=True)
with tempfile.TemporaryDirectory() as folder:
    for name in (sys.argv[1:] or []):
        path = ELEMENTS + name
        live = (land.REPO / path).read_text()
        if name.endswith("⏳️busy-sign/🟦️.tsx"):
            content = once(live, " text-sm shadow-lg", " text-sm")
        elif name.endswith("✍️input-views/🟦️.tsx"):
            lines = live.split("\n")
            listed = [index for index, line in enumerate(lines) if "id={completionListId}" in line and "shadow-md" in line]
            assert listed, "no completion list with a shadow"
            for index in listed:
                lines[index] = once(lines[index], " shadow-md", "")
            content = "\n".join(lines)
        elif name.endswith("🗺️navigator/🟦️.tsx"):
            content = live
            assert "shadow-" not in content and " rounded " not in content
        else:
            content = words(live, base[path].decode(), new[path].decode(), pathlib.Path(folder))
        target = OUT / path
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(content)
        print("resolved", name)
