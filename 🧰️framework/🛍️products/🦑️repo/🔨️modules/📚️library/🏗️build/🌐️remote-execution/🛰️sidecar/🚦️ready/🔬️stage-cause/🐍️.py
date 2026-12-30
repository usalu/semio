"""🔬️ Independent model of the stage cause: applies the declared patterns and texts with Python `re`, folds the blocker summary with the blocker report's rules and hashes the blocker fingerprint with `hashlib`, printing one cause per vector.
Usage: 🐍️.py <stage-cause schema> <blocker-report schema> <vectors>
@see ./🧬️schema/🔣️.json
@see ../📣️blocker-report/🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import hashlib,json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["CausePolicy"]["const"]
REPORT=json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
VECTORS=json.load(open(sys.argv[3],encoding="utf-8"))
TEXTS=POLICY["texts"]
FLUX=json.load(open(__file__.rsplit("/",2)[0]+"/🌬️source-in-flux/🧬️schema/🔣️.json",encoding="utf-8"))["definitions"]["Policy"]["const"]
STOP={"and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"}

def fill(text,values):
    return re.sub(r"\{(\w+)\}",lambda m:values.get(m.group(1),""),text)

def groups(match):
    return {str(i+1):(value or "") for i,value in enumerate(match.groups())}

def english(text):
    return re.sub(POLICY["bilingualTail"],"",text,count=1).strip()

def rows_of(lines):
    return [row for row in (re.sub(POLICY["ansi"],"",line) for line in lines) if row.strip()]

def wrapper(row):
    return any(re.search(pattern,row) for pattern in POLICY["wrapperPatterns"])

def relative(path,root):
    path=path.replace("\\","/")
    base=root.replace("\\","/").rstrip("/")
    cut=re.match(FLUX["snapshotRoot"],path)
    if cut:
        found=path[cut.end():]
    elif base and path.startswith(base+"/"):
        found=path[len(base)+1:]
    elif path.startswith("/") or re.match(r"^[A-Za-z]:/",path):
        return None
    else:
        found=re.sub(r"^(?:\./)+","",path)
    return None if found=="" or set(found.split("/"))&set(FLUX["ignoredSegments"]) else found

def first_error(lines,root):
    rows=rows_of(lines)
    rank,found=None,None
    for index,row in enumerate(rows):
        if wrapper(row):
            continue
        for rule in POLICY["errorPatterns"]:
            match=re.search(rule["pattern"],row)
            following=rows[index+1:index+1+len(rule.get("then",[]))]
            if not match or len(following)<len(rule.get("then",[])) or not all(re.search(pattern,line) for pattern,line in zip(rule.get("then",[]),following)):
                continue
            if rank is None or rule["rank"]<rank:
                values=groups(match)
                if rule.get("path"):
                    values["1"]=relative(values["1"],root) or values["1"]
                text=fill(rule.get("render","{1}"),values)
                if rule.get("next") and index+1<len(rows):
                    text+=": "+rows[index+1].strip()
                text=english(text)
                if text:
                    rank,found=rule["rank"],text[:POLICY["maximumErrorCharacters"]]
            break
    return found

def last_line(lines):
    for row in reversed(rows_of(lines)):
        line=english(row)[:POLICY["maximumLineCharacters"]]
        for rule in POLICY["waitingPatterns"]:
            match=re.search(rule["pattern"],row)
            if match:
                return {"line":line,"key":fill(rule["key"],groups(match)).strip(),"waiting":True}
        if not wrapper(row):
            return {"line":line,"key":line,"waiting":False}
    return None

def stopper(run):
    if run.get("warden") is not None:
        return "warden"
    for table,key in ((POLICY["stopReasons"],run.get("stopReason")),(POLICY["senders"],run.get("sender")),(POLICY["outcomeStoppers"],run.get("outcome"))):
        if key is not None and key in table:
            return table[key]
    return None

def cause(run):
    stopped=stopper(run)
    error=first_error(run["lines"],run.get("root",""))
    last=last_line(run["lines"])
    if stopped is not None:
        kind=POLICY["kinds"][stopped]
    elif error is not None:
        kind="error"
    elif run["signal"] is not None:
        kind="signal"
    elif last is None:
        kind="no-output"
    else:
        kind="exit"
    variant="waiting" if last and last["waiting"] else "error" if error is not None else "line" if last else "none"
    unknown=TEXTS["unknown"]
    def values(language,stable):
        if run["exit"] is not None:
            ending=fill(TEXTS["ending"]["exit"][language],{"exit":str(run["exit"])})
        elif run["signal"] is not None:
            ending=fill(TEXTS["ending"]["signal"][language],{"signal":run["signal"]})
        else:
            ending=TEXTS["ending"]["none"][language]
        shown=(last["key"] if stable else last["line"]) if last else ""
        line=error if variant=="error" else shown
        warden=run.get("warden")
        return {"error":error or "","line":shown,"detail":fill(TEXTS["detail"][variant][language],{"line":line}),"ending":ending,
                "seconds":unknown if run.get("seconds") is None else str(run["seconds"]),"reason":warden["reason"] if warden else unknown,"megabytes":str(warden["megabytes"]) if warden else unknown}
    return {"kind":kind,"firstError":error,"exitCode":run["exit"],"signal":run["signal"],"stoppedBy":stopped,
            "summary":fill(TEXTS["summaries"][kind],values("en",True)).strip(),
            "en":fill(TEXTS["kinds"][kind]["en"],values("en",False)).strip(),"de":fill(TEXTS["kinds"][kind]["de"],values("de",False)).strip()}

def blocker_summary(text,code):
    for rule in REPORT["summaryRules"]:
        text=re.sub(rule["pattern"],rule["replacement"],text)
    return text.strip()[:REPORT["maximumSummaryCharacters"]].strip() or code

def normalize(text):
    found=[token for token in re.split(r"[\W_]+",text.lower()) if len(token)>=3 and token not in STOP]
    return " ".join(sorted(set(found),key=lambda token:token.encode("utf-8")))

def fingerprint(text):
    return hashlib.sha256(f"{REPORT['category']}\n{normalize(REPORT['area'])}\n{normalize(text)}".encode("utf-8")).hexdigest()

causes=[]
for row in VECTORS["causes"]:
    found=cause(row["input"])
    found["blockerSummary"]=blocker_summary(found["summary"],"stage-failed")
    found["fingerprint"]=fingerprint(found["blockerSummary"])
    causes.append(found)
print(json.dumps({"causes":causes},ensure_ascii=False))
