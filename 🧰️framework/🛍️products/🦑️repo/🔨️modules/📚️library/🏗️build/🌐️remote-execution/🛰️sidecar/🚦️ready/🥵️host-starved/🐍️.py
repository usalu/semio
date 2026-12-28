"""🥵️ Independent model of the host-starved class with Python `re`: counts preemptions, decides the bound, the class, the wait and the kept failure, one answer per vector.
Usage: 🐍️.py <host-starved schema> <stage-cause schema> <vectors>
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import datetime,json,math,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
CAUSE=json.load(open(sys.argv[2],encoding="utf-8"))["definitions"]["CausePolicy"]["const"]
VECTORS=json.load(open(sys.argv[3],encoding="utf-8"))

def plain(line):
    return re.sub(CAUSE["ansi"],"",line)

def matches(line,patterns):
    return any(re.search(pattern,plain(line)) for pattern in patterns)

def preemptions(lines):
    return sum(1 for line in lines if matches(line,POLICY["preemptionPatterns"]))

def real_error(lines):
    for line in lines:
        row=plain(line)
        if matches(row,POLICY["unfundablePatterns"]) or any(re.search(pattern,row) for pattern in CAUSE["wrapperPatterns"]):
            continue
        if any(re.search(rule["pattern"],row) for rule in CAUSE["errorPatterns"]):
            return True
    return False

def waiting(lines):
    for row in reversed([plain(line) for line in lines if plain(line).strip()]):
        line=re.sub(CAUSE["bilingualTail"],"",row,count=1).strip()
        if any(re.search(rule["pattern"],row) for rule in CAUSE["waitingPatterns"]):
            return matches(line,POLICY["waitingPatterns"])
        if not any(re.search(pattern,row) for pattern in CAUSE["wrapperPatterns"]):
            return False
    return False

def starved(run):
    if not run["speculative"]:
        return False
    if run["bound"]:
        return True
    if real_error(run["lines"]):
        return False
    if any(matches(line,POLICY["unfundablePatterns"]) for line in run["lines"]):
        return True
    preempted=run["preemptions"]>0 or preemptions(run["lines"])>0
    return (preempted and (run["stopped"] or run["exit"]==POLICY["exit"])) or (run["stopped"] and waiting(run["lines"]))

def bound(row):
    if row["preemptions"]>=POLICY["preemptionMaximum"]:
        return "preemptions"
    if (row["preemptions"]>0 or row["waiting"]) and row["elapsedMs"]>POLICY["totalMaximumMilliseconds"]:
        return "total"
    return None

def wait(count,unit):
    base=POLICY["retryInitialMilliseconds"]*2**max(0,count-1)
    return min(POLICY["retryMaximumMilliseconds"],math.floor(base*(1+unit*POLICY["retryJitterBasisPoints"]/10000)+0.5))

def failure(row):
    previous,upcoming=row["previous"],row["next"]
    kept=previous is not None and all(previous[key]==upcoming[key] for key in ("stage","digest")) and previous["code"] in row["degradingCodes"]
    return {**(previous if kept else upcoming),"nextAttemptMs":upcoming["atMs"]+wait(row["count"],row["unit"])}

def starvation(row):
    count,first,last,stage=0,None,None,None
    for step in row["steps"]:
        if step["stage"]!=stage:
            count,first,stage=0,step["atMs"],step["stage"]
        count,last=count+1,step["atMs"]
    stamp=lambda ms:datetime.datetime.fromtimestamp(ms/1000,datetime.timezone.utc).isoformat(timespec="milliseconds").replace("+00:00","Z")
    fields={"stage":stage,"count":str(count),"first":stamp(first),"last":stamp(last)}
    text={language:re.sub(r"\{(\w+)\}",lambda m:fields[m.group(1)],POLICY["texts"]["waited"][language]) for language in ("en","de")}
    return {"stage":stage,"count":count,"firstMs":first,"lastMs":last,**text}

print(json.dumps({"runs":[{"starved":starved(row["input"]),"preemptions":preemptions(row["input"]["lines"])} for row in VECTORS["runs"]],
                  "bounds":[bound(row["input"]) for row in VECTORS["bounds"]],
                  "waits":[wait(row["count"],row["unit"]) for row in VECTORS["waits"]],
                  "failures":[failure(row) for row in VECTORS["failures"]],
                  "starvations":[starvation(row) for row in VECTORS["starvations"]]},ensure_ascii=False))
