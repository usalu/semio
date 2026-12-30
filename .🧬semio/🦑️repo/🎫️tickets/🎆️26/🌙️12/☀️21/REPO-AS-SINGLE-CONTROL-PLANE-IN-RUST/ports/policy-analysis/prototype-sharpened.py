"""🔬️ Prototype of the two sharpened statutes over the tracked sources, with a random sample of each.

Usage (from the repository root): python3 -I prototype-sharpened.py <sample output json>"""

import json, random, re, subprocess, sys

ATTRIBUTE_END = re.compile(r"[\])]\s*$")
EMOJI = re.compile(r"^[\U0001F000-\U0001FAFF\u2139\u2194-\u21AA\u231A-\u23FA\u24C2\u25AA-\u27BF\u2934\u2935\u2B05-\u2B55\u3030\u303D\u3297\u3299]")
EXPORTED = {
    "rs": re.compile(r"^\s*pub\s+(?:(?:const|async|unsafe)\s+)*(?:fn|struct|enum|trait|type|const|static|union)\s+(?:mut\s+)?([A-Za-z_]\w*)"),
    "ts": re.compile(r"^export\s+(?:default\s+)?(?:(?:declare|abstract|async)\s+)*(?:function\*?|class|interface|type|enum|const|let)\s+([A-Za-z_$][\w$]*)"),
    "py": re.compile(r"^(?:async\s+)?(?:def|class)\s+([A-Za-z]\w*)"),
    "go": re.compile(r"^(?:func\s+(?:\([^)]*\)\s*)?|type\s+|var\s+|const\s+)([A-Z]\w*)"),
}
DECLARATION = {
    "rs": re.compile(r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:(?:const|async|unsafe)\s+)*(?:fn|struct|enum|trait|type|const|static|union|impl)\b"),
    "ts": re.compile(r"^(?:export\s+)?(?:default\s+)?(?:(?:declare|abstract|async)\s+)*(?:function\*?|class|interface|type|enum|const|let|var)\s"),
    "py": re.compile(r"^(?:async\s+)?(?:def|class)\s|^[A-Z_]{3,}\s*="),
    "go": re.compile(r"^(?:func|type|var|const)\b"),
}
REGION = re.compile(r"^\s*(?://|#)\s*#?(region|endregion)\b")
TEST_SEGMENT = re.compile(r"(?:^|/)[^/A-Za-z]*(?:tests?|benchmarks?|fixtures|stories|testing)(?:/|$)|(?:_test|\.test|\.spec|\.story|_benchmark)\.[a-z]+$|(?:^|/)test_")


def docstring(lines, at, language):
    """📖️ The first text line of the docstring of the definition on line `at`, or None."""
    index = at - 1
    while index >= 0:
        line = lines[index].strip()
        if line.startswith(("#[", "#![", "@")):
            index -= 1
        elif ATTRIBUTE_END.search(line) and not line.startswith(("//", "/*", "*", "#")):
            opener = next((back for back in range(index, max(index - 40, -1), -1) if lines[back].lstrip().startswith(("#[", "@"))), None)
            if opener is None:
                break
            index = opener - 1
        else:
            break
    block = []
    if language == "py":
        for line in lines[at + 1 : at + 12]:
            text = line.strip()
            if text.startswith(('"""', 'r"""', "'''")):
                return text.lstrip("r\"'").strip() or "."
            if block or text.endswith(":"):
                continue
    while index >= 0:
        line = lines[index].strip()
        if language == "rs" and line.startswith("///"):
            block.insert(0, line[3:].strip())
        elif language in ("go", "py") and line.startswith("//" if language == "go" else "#"):
            block.insert(0, line.lstrip("/#").strip())
        elif language == "ts" and line.endswith("*/"):
            while index >= 0 and not lines[index].strip().startswith("/*"):
                block.insert(0, lines[index].strip().rstrip("*/").lstrip("* ").strip())
                index -= 1
            block.insert(0, lines[index].strip().strip("/*").strip())
            break
        else:
            break
        index -= 1
    return next((text for text in block if text), None)


def main(target):
    listed = subprocess.run(["git", "ls-files", "-z", "--", "🧰️framework", "✏️s", "🌎️hub", "♻️mit-bestand", "🏢️semio-tech"], capture_output=True, check=True, env={"GIT_OPTIONAL_LOCKS": "0", "PATH": "/usr/bin:/bin"}).stdout.decode().split("\0")
    orphans, summaries = [], []
    for path in listed:
        language = {"rs": "rs", "ts": "ts", "tsx": "ts", "py": "py", "go": "go"}.get(path.rsplit(".", 1)[-1])
        if not language or TEST_SEGMENT.search(path) or "🗑️generated" in path or "🤖️generated" in path:
            continue
        try:
            lines = open(path, encoding="utf8").read().split("\n")
        except (OSError, UnicodeDecodeError):
            continue
        depth, regions = 0, any(REGION.match(line) for line in lines)
        for at, line in enumerate(lines):
            marker = REGION.match(line)
            if marker:
                depth += 1 if marker[1] == "region" else -1
                continue
            if regions and depth == 0 and DECLARATION[language].match(line) and (language != "rs" or not line.startswith((" ", "\t"))):
                orphans.append((path, at + 1, line.strip()[:120]))
            found = EXPORTED[language].match(line)
            if found:
                text = docstring(lines, at, language)
                if text is None:
                    summaries.append((path, at + 1, "none", line.strip()[:120]))
                elif not EMOJI.match(text):
                    summaries.append((path, at + 1, "no emoji", line.strip()[:120]))
    chance = random.Random(20261223)
    result = {"orphan": {"count": len(orphans), "sample": chance.sample(orphans, min(20, len(orphans)))}, "summary": {"count": len(summaries), "none": sum(row[2] == "none" for row in summaries), "sample": chance.sample(summaries, min(20, len(summaries)))}}
    open(target, "w", encoding="utf8").write(json.dumps(result, ensure_ascii=False, indent=1))


if __name__ == "__main__":
    main(sys.argv[1])
