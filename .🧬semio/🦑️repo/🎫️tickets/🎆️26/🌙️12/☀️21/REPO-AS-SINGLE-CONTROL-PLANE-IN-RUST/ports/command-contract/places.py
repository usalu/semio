"""🗂️ Sorts every listed one-language place by crate and proposed class; writes `errors-places.tsv` and the table in `errors.md`."""
import collections, pathlib, re, sys

here = pathlib.Path(__file__).resolve().parent
repo = pathlib.Path.cwd() / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
sys.path.insert(0, str(repo / "⌨️cli/🚥️outcome/🧪️tests"))
oracle = __import__("🐍️")

INVARIANT = re.compile(r"poison|invariant|impossible|unreachable|serializ|encode|lost its|observed .* twice|already (held|taken|consumed|started)|must be (a|an) (string|object|array|number)|out of range|overflow|channel (closed|dropped)|thread|worker (stopped|died|panicked)|lock (poisoned|failed)", re.I)
rows = []
texts = {}
for found in oracle.scan(repo):
    kind, place = found.split(": ", 1)
    if kind != "language":
        continue
    path, line = place.rsplit(":", 1)
    text = texts.setdefault(path, (repo / path).read_text(encoding="utf8").split("\n"))[int(line) - 1].strip()
    folder = (repo / path).parent
    while folder != repo and not (folder / "📦️packages/🦀️rust/Cargo.toml").is_file():
        folder = folder.parent
    printed = not re.search(r"return Err\(|CliError::(Message|Usage)\(", text)
    proposed = "printed" if printed else "internal?" if INVARIANT.search(text) else "reachable"
    rows.append((folder.relative_to(repo).as_posix(), proposed, path, int(line), text[:180]))
rows.sort()
if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
(here / "errors-places.tsv").write_text("crate\tclass\tfile\tline\ttext\n" + "".join("\t".join(map(str, row)).replace("\n", " ") + "\n" for row in rows), encoding="utf8")
counts = collections.defaultdict(collections.Counter)
for row in rows:
    counts[row[0]][row[1]] += 1
table = "| Crate (below `M/`) | reachable | internal? | printed | total |\n|---|---|---|---|---|\n"
for crate, found in sorted(counts.items(), key=lambda item: (-sum(item[1].values()), item[0])):
    table += f"| `{crate}` | {found['reachable']} | {found['internal?']} | {found['printed']} | {sum(found.values())} |\n"
total = collections.Counter(row[1] for row in rows)
table += f"| **{len(counts)} crates** | {total['reachable']} | {total['internal?']} | {total['printed']} | {len(rows)} |\n"
guide = here / "errors.md"
body = guide.read_text(encoding="utf8").split("<!-- places -->")[0]
guide.write_text(body + "<!-- places -->\n" + table, encoding="utf8")
print(len(rows), dict(total), len(counts))
