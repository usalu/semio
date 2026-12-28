"""🔮️ Independent verdict of the command cases from the policy, with `shlex` of the standard library splitting the shell texts."""
import json,pathlib,re,shlex,sys
policy,fixture=(json.loads(pathlib.Path(path).read_text(encoding="utf8")) for path in sys.argv[1:3])
def name(program):
    base=re.sub(r"\.(exe|cmd|bat)$","",re.split(r"[\\/]",program)[-1].lower())
    return policy["aliases"].get(base,base)
def commands(text):
    lexer=shlex.shlex(text,posix=True,punctuation_chars=";&|()");lexer.whitespace_split=True
    part=[]
    for word in [*lexer,";"]:
        if set(word)<=set(";&|()"):
            while part and re.match(r"^[A-Za-z_]\w*=",part[0]): part.pop(0)
            if part: yield part
            part=[]
        else: part.append(word)
def own(word): return word.startswith("$TMP") or re.fullmatch(r"(/dev/)?r?disk7(s\d+)*",word) is not None
def changes(argv):
    program,*words=argv
    while name(program) in policy["wrappers"]:
        while re.fullmatch(r"-.*|[A-Za-z_]\w*=.*|\d+",words[0]): words.pop(0)
        program,*words=words
    base=name(program)
    if base in policy["shells"]: return any(changes(part) for part in commands(words[words.index("-c")+1]))
    rule=policy["programs"].get(base)
    if rule is None: return False
    lower=[word.lower() for word in words];verb=next((word for word in lower if not word.startswith("-")),None)
    if rule.get("always"): return True
    if "confined" in rule:
        if not words or lower[0] in rule["confined"] or " ".join(lower[:2]) in rule["confined"]: return False
        operands=[word for word in words if re.match(r"^(\$|/)",word) or re.fullmatch(r"r?disk\d+(s\d+)*",word)]
        return not operands or not all(map(own,operands))
    if "unlessFirst" in rule: return bool(lower) and lower[0] not in rule["unlessFirst"]
    if "unlessAny" in rule: return not set(lower)&set(rule["unlessAny"])
    if "patterns" in rule: return any(re.search(pattern," ".join(words),re.I) for pattern in rule["patterns"])
    return verb in rule.get("verbs",[]) or any(word in rule.get("words",[]) or word.startswith(tuple(rule.get("starts",[]))) for word in lower) or ("contains" in rule and any(rule["contains"] in word for word in words))
print(json.dumps([changes(list(case["argv"])) for case in fixture["cases"]]))
