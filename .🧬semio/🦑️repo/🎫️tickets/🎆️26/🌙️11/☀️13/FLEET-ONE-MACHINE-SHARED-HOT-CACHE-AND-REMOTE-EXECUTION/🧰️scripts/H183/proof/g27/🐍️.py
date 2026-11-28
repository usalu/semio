"""🪪️ Independent Python oracle of the cargo request shape (standard library only): reads the corpus and the policy file and prints the shape of every request."""
import json, sys

corpus = json.load(open(sys.argv[1], encoding="utf-8"))
policy = json.load(open(sys.argv[2], encoding="utf-8"))["definitions"]["Policy"]["const"]
VALUED, JOINED, OUTPUT, RUN, RUNNER = (set(policy[name]) for name in ("valued", "joined", "outputOnly", "runOnly", "runner"))
ALIAS = {"-p": "--package", "-F": "--features"}

def shape(argv):
    sub, rest = (argv[0] if argv else ""), list(argv[1:])
    own, after = (rest, []) if "--" not in rest else (rest[:rest.index("--")], rest[rest.index("--") + 1:])
    builds, prints, runs, filters, lists = [], [], [], [], {}
    i = 0
    while i < len(own):
        word = own[i]
        head = word.split("=", 1)[0] if word.startswith("--") else word
        packed = not word.startswith("--") and len(word) > 2 and word[:2] in VALUED
        if head in VALUED or packed:
            if packed:
                option, value = word[:2], word[2:]
            elif word.startswith("--") and "=" in word:
                option, value = word.split("=", 1)
            else:
                option, value = word, (own[i + 1] if i + 1 < len(own) else "")
                i += 1
            if option in JOINED:
                lists.setdefault(ALIAS.get(option, option), []).extend(part for part in value.replace(",", " ").split() if part)
            else:
                (prints if option in OUTPUT else builds).append(option + "=" + value)
        elif word in RUN:
            runs.append(word)
        elif word in OUTPUT:
            prints.append(word)
        elif word.startswith("-"):
            builds.append(word)
        elif sub in RUNNER:
            filters.append("filter=" + word)
        else:
            builds.append(word)
        i += 1
    for option, values in lists.items():
        builds.append(option + "=" + ",".join(sorted(set(values))))
    return {"subcommand": sub, "builds": sorted(set(builds)), "prints": sorted(set(prints)), "runs": sorted(set(runs)) + filters + ["arg=" + a for a in after]}

print(json.dumps([shape(request) for request in corpus["requests"]]))
