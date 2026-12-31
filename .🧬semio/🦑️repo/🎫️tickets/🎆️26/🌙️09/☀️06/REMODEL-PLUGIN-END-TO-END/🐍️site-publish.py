"""📤️ Stages a bundled Remodel site for exact verification before GitHub Pages installation."""
from html.parser import HTMLParser
from pathlib import Path
from tempfile import NamedTemporaryFile
from urllib.parse import unquote, urlsplit
import json
import os
import re
import shutil
import sys

UNUSED = ("🖼️assets/🖼️images", "🖼️assets/🌱️metabolism", "🖼️assets/🗺️tile-proxy", "🖼️assets/🏚️abbau-aufbau", "🖼️assets/🏗️builder", "🖼️assets/📦️packages", "🖼️assets/🔍️resolver",
          "🖼️assets/🌐️published-page", "🔌️plugin-modules/📸️remodel/🧾️sources.json", "🔌️plugin-modules/📸️remodel/interfaces", "🔌️plugin-modules/📸️remodel/semio_hub_remodel_component.d.ts", "🔌️plugin-modules/🪞️vendor/🔤️guestslim-typst-fonts.bin")
DESIGN_SOURCES = json.loads(Path(__file__).with_name("🧫️remodel-pages-design-sources.json").read_text(encoding="utf-8"))
GENERATED = {".nojekyll", "CNAME", "index.html", "404.html", "🌐️.html"}
PROTECTED = {".git", ".DS_Store", "README.md"}
MISSING_PAGE = """<!doctype html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="color-scheme" content="light dark">
  <title>404 · Remodel</title>
</head>
<body>
  <main>
    <section lang="en"><h1>Page not found</h1><p><a href="/">Open Remodel</a></p></section>
    <section lang="de"><h2>Seite nicht gefunden</h2><p><a href="/">Remodel öffnen</a></p></section>
  </main>
</body>
</html>
"""


class EntryAssets(HTMLParser):
    def __init__(self):
        super().__init__()
        self.paths = set()
        self.descriptions = 0

    def handle_starttag(self, tag, attributes):
        attrs = dict(attributes)
        if tag == "meta" and (attrs.get("name") or "").casefold() == "description":
            self.descriptions += 1
        reference = attrs.get("src" if tag == "script" else "href") if tag in {"script", "link"} else None
        if not reference:
            return
        url = urlsplit(reference)
        if url.scheme == "data":
            return
        path = Path(unquote(url.path).lstrip("/"))
        if url.scheme or url.netloc or not path.parts or ".." in path.parts:
            raise ValueError(f"Invalid entry asset {reference}")
        self.paths.add(path.as_posix())


def replace_file(destination, write):
    destination.parent.mkdir(exist_ok=True, parents=True)
    with NamedTemporaryFile(dir=destination.parent, delete=False) as output:
        temporary = Path(output.name)
        try:
            write(output)
            output.close()
            os.replace(temporary, destination)
        finally:
            output.close()
            temporary.unlink(missing_ok=True)


def stage(site, target):
    generated = (Path(__file__).parent / "🗑️generated").resolve()
    if not all(path != generated and path.is_relative_to(generated) for path in (site, target)):
        raise ValueError("stage the build and candidate inside this ticket; use verification and install for GitHub Pages")
    if any((path / ".git").exists() or (path / ".git").is_symlink()
           for path in (target, *target.parents) if path != generated and path.is_relative_to(generated)):
        raise ValueError("use verification and install for a repository target")
    if site == target or site in target.parents or target in site.parents:
        raise ValueError("build and candidate must be distinct")
    page = (site / "index.html").read_text(encoding="utf-8")
    page = re.sub(r'\s*<script type="module">import \{ injectIntoGlobalHook \}.*?</script>', "", page, flags=re.S)
    entry = EntryAssets()
    entry.feed(page)
    title = '<title>semio · Remodel</title>'
    if not entry.descriptions:
        title += '\n    <meta name="description" content="Turn photos and videos into textured 3D meshes in your browser." />'
    page, titles = re.subn(r"<title>.*?</title>", title, page)
    if titles != 1 or entry.descriptions > 1 or "injectIntoGlobalHook" in page:
        raise ValueError("the entry page has invalid metadata or a development script")
    files = {}
    for path in sorted(site.rglob("*")):
        relative = path.relative_to(site)
        name = relative.as_posix()
        if any(part in PROTECTED for part in relative.parts) or name in GENERATED:
            continue
        if name in DESIGN_SOURCES or any(name == unused or name.startswith(unused + "/") for unused in UNUSED):
            continue
        if path.is_symlink() or not (path.is_dir() or path.is_file()):
            raise ValueError(f"Unsupported build output {name}")
        if path.is_file():
            size = path.stat().st_size
            if size > 100_000_000:
                raise ValueError(f"Build output exceeds the Pages file limit: {name}")
            files[name] = size
    if not entry.paths or entry.paths - files.keys():
        raise ValueError(f"Missing entry assets: {', '.join(sorted(entry.paths - files.keys()))}")
    pages = {"index.html": page, "404.html": MISSING_PAGE, "🌐️.html": page,
             "CNAME": "remodel.semio-tech.com\n", ".nojekyll": ""}
    for name in (*files, *pages):
        destination = target / name
        for path in (destination, *destination.parents):
            if path == target:
                break
            if path.is_symlink() or (path.exists() and not (path.is_file() if path == destination else path.is_dir())):
                raise ValueError(f"Invalid publishing path {path.relative_to(target)}")
    for name in files:
        with (site / name).open("rb") as source:
            replace_file(target / name, lambda output: shutil.copyfileobj(source, output))
    for name in ("404.html", "🌐️.html", "CNAME", ".nojekyll", "index.html"):
        replace_file(target / name, lambda output: output.write(pages[name].encode("utf-8")))
    largest = max(files, key=files.get)
    total = sum(files.values()) + sum(len(text.encode("utf-8")) for text in pages.values())
    print(f"{len(files) + len(pages)} files, {total / 1e6:.1f} MB, largest {files[largest] / 1e6:.1f} MB {largest}")


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("usage: site-publish.py <build> <candidate>")
    try:
        stage(*(Path(argument).resolve() for argument in sys.argv[1:3]))
    except (OSError, ValueError) as error:
        sys.exit(str(error))
