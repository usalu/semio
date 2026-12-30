import re, sys
limit = int(sys.argv[1])
for path in sys.argv[2:]:
    print("=====", path[-34:])
    for block in re.split(r'(?m)^(?=--- (?:"?a/|/dev/null))', open(path, encoding="utf8").read()):
        head = re.search(r'^--- (.*)\n\+\+\+ (.*)$', block, re.M)
        if not head: continue
        lines = [line for line in block.split("\n")[2:] if line and line[0] in "+-"]
        test = "🧪" in head.group(1) + head.group(2)
        print("##", head.group(2)[-95:], "+%d -%d" % (sum(l[0] == "+" for l in lines), sum(l[0] == "-" for l in lines)), "TEST" if test else "")
        if not test and limit and not head.group(2).endswith(".lock"): print("\n".join(l[:520] for l in lines)[:limit])
