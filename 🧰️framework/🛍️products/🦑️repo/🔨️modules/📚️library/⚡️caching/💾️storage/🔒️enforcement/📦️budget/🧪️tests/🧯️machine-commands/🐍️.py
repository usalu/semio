"""🔮️ Independent verdict of the command cases from the policy, with `shlex` of the standard library splitting the shell texts."""
import json,pathlib,re,shlex,sys
policy,fixture=(json.loads(pathlib.Path(path).read_text(encoding="utf8")) for path in sys.argv[1:3])
def name(program):
    base=re.sub(r"\.(exe|cmd|bat)$","",re.split(r"[\\/]",program)[-1].lower())
    return policy["aliases"].get(base,base)
def commands(text,functions):
    text=re.sub(r"\n",";\n",text)
    lexer=shlex.shlex(text,posix=True,punctuation_chars=";&|()");lexer.whitespace_split=True;lexer.commenters="#"
    part=[];bodies=[]
    for word in [*lexer,";"]:
        if set(word)<=set(";&|()"):
            if "()" in word and len(part)==1: functions[part[0]]=False;bodies.append(part[0]);part=[];continue
            while part and (part[0] in ("{","}") or re.match(r"^[A-Za-z_]\w*=",part[0])):
                if part.pop(0)=="}" and bodies: bodies.pop()
            if part==["$@"] and bodies: functions[bodies[-1]]=True
            elif part[:2]==["export","-f"]: functions.setdefault("exported",set()).update(part[2:])
            else:
                while part and part[0] in functions and part[0]!="exported":
                    part=part[1:] if functions[part[0]] else []
                if part: yield part
            part=[]
        else: part.append(word)
def own(word): return word.startswith(("$TMP","$ART")) or re.fullmatch(r"(/dev/)?r?disk7(s\d+)*",word) is not None
def filled(text,params):
    if "()" in text or re.search(r"(^|[;\n])\s*shift\b",text): return text
    def value(match):
        if match.group(0).startswith("'"): return match.group(0)
        name=match.group(1) or match.group(2)
        if name in ("@","*"):
            return " ".join(params[1:])
        return params[int(name)] if int(name)<len(params) else match.group(0)
    return re.sub(r"""'[^']*'|"\$(?:([0-9@*])|\{([0-9]+)\})"|\$(?:([0-9@*])|\{([0-9]+)\})""",lambda m: value(_Match(m)),text)
class _Match:
    def __init__(self,m): self.m=m
    def group(self,index):
        if index==0: return self.m.group(0)
        return self.m.group(index) or self.m.group(index+2)
def changes(argv,inherited=None):
    program,*words=argv
    while name(program) in policy["wrappers"]:
        if name(program)=="command" and words[0] in ("-v","-V"): return False
        while re.fullmatch(r"-.*|[A-Za-z_]\w*=.*|\d+",words[0]): words.pop(0)
        program,*words=words
    base=name(program)
    if base in policy["shells"]:
        at=words.index("-c")
        if "-n" in words[:at]: return False
        functions=dict.fromkeys(inherited or (),False) if base=="bash" else {}
        return any([changes(part,functions.get("exported")) for part in commands(filled(words[at+1],words[at+2:]),functions)])
    rule=policy["programs"].get(base)
    if rule is None: return False
    lower=[word.lower() for word in words];verb=next((word for word in lower if not word.startswith("-")),None)
    if rule.get("always"): return True
    if "confined" in rule:
        if not words or lower[0] in rule["confined"] or " ".join(lower[:2]) in rule["confined"]: return False
        if any(re.search(r"\$(?:[0-9@*]|\{(?:[0-9]+|[@*])\})",word) for word in words): return True
        operands=[word for word in words if re.match(r"^(\$|/)",word) or re.fullmatch(r"r?disk\d+(s\d+)*",word)]
        if not operands: return lower[-1] not in policy["helps"]
        return not all(map(own,operands))
    if "unlessFirst" in rule: return bool(lower) and lower[0] not in rule["unlessFirst"]
    if "unlessAny" in rule: return not set(lower)&set(rule["unlessAny"])
    if "patterns" in rule: return any(re.search(pattern," ".join(words),re.I) for pattern in rule["patterns"])
    return verb in rule.get("verbs",[]) or any(word in rule.get("words",[]) or word.startswith(tuple(rule.get("starts",[]))) for word in lower) or ("contains" in rule and any(rule["contains"] in word for word in words))
print(json.dumps([changes(list(case["argv"])) for case in fixture["cases"]]))
