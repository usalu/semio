"""🧭️ Corrects the ISO 16757 clause citations to the published tables of contents. Usage: python <script> <subset folder> [--write]; without --write it lists what still differs."""
import glob
import re
import sys

PAIR = re.compile(r'"([1245])",(\s*)"(\d+(?:\.\d+)*)"')
ID = re.compile(r'"(iso16757\.[^"]+)"')
RULES = [
    (r"1\.5\.1\.lifecycle|1\.5\.1\.name", "1", "3.1"),
    (r"1\.5\.1\.dictionary|1\.5\.groupSubject|1\.5\.3\.dictProp", "1", "3.7"),
    (r"1\.3\.2\.(seriesGeom|variantGeom)|1\.6\.variantGeom", "1", "7.2"),
    (r"1\.3\.2\.", "1", "9"),
    (r"1\.5\.[23]\.", "1", "9.1"),
    (r"1\.5\.2\.required", "1", "9.1"),
    (r"1\.6\.(dataType|cardinality|unit|valueUnit)", "1", "9.1"),
    (r"1\.6\.1\.domain|1\.6\.param", "1", "3.3"),
    (r"1\.6\.4\.", "1", "4.2"),
    (r"1\.6\.article", "1", "7.1"),
    (r"1\.7\.", "1", "6"),
    (r"2\.5\.1\.objectId|2\.geometry", "2", "5"),
    (r"2\.5\.1\.primitive", "2", "7.1"),
    (r"2\.5\.3\.5\.space", "2", "5.3"),
    (r"2\.5\.4\.ports|2\.6\.1\.port", "2", "5.5"),
    (r"2\.6\.1\.shape|2\.7\.1\.volume", "2", "5.1"),
    (r"2\.7\.1\.bbox", "2", "6.1"),
    (r"2\.6\.2\.", "2", "6.5"),
    (r"4\.4\.3\.(structure|\{|reference)", "4", "4.2"),
    (r"4\.media", "1", "7.4"),
    (r"4\.5\.1\.(property|constraint)", "4", "4.5"),
    (r"4\.5\.1\.controlledList", "4", "6.3.2"),
    (r"4\.5\.applicable", "4", "5.2.2"),
]

root, write = sys.argv[1], "--write" in sys.argv
changed = 0
for path in sorted(glob.glob(root + "/🧬️schema/💡️inferences/⚖️checks/**/*.rs", recursive=True)):
    if "🧪️tests" in path:
        continue
    text = open(path, encoding="utf-8").read()
    ids = list(ID.finditer(text))

    def cite(match):
        global changed
        before = [i for i in ids if i.end() <= match.start()]
        if not before or match.start() - before[-1].end() > 400:
            return match.group(0)
        key = before[-1].group(1)[len("iso16757."):]
        for pattern, part, section in RULES:
            if re.match(pattern, key) and (match.group(1), match.group(3)) != (part, section):
                changed += 1
                print(f"{key}: {match.group(1)} §{match.group(3)} -> {part} §{section}")
                return f'"{part}",{match.group(2)}"{section}"'
            if re.match(pattern, key):
                break
        return match.group(0)

    result = PAIR.sub(cite, text)
    if write and result != text:
        open(path, "w", encoding="utf-8").write(result)
print(f"{changed} citations {'corrected' if write else 'differ'}")
