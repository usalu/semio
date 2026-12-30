"""🧭 Pure review classifier for already-verified custody observations."""
import json
from pathlib import Path

DOMAINS={"rootPinned":{True,False},"ownerFenced":{True,False},"intent":{"valid","missing","torn"},"custody":{"valid","missing","torn"},"commit":{"valid","missing","torn"},"displaced":{"absent","verified","unsupported"},"snapshot":{"missing","verified","invalid"},"target":{"absent","original","retained","peer","other","unknown"},"unmovedProved":{True,False}}
SCOPES={"park-root":"root","park-path":"path","restore-no-replace":"path","record-restored":"path","record-cancel":"path","retain-continue":"none"}

def classify(facts):
    """🔒 Refuse uncertainty; return only an action proposal and its blocking scope."""
    if not isinstance(facts,dict) or set(facts)!=set(DOMAINS):return {"decision":"park-root","scope":"root"}
    for key,domain in DOMAINS.items():
        value=facts[key]
        if key in ("rootPinned","ownerFenced","unmovedProved"):
            if type(value) is not bool:return {"decision":"park-root","scope":"root"}
        elif not isinstance(value,str) or value not in domain:return {"decision":"park-root","scope":"root"}
    f=facts
    if not f["rootPinned"] or f["intent"]!="valid":decision="park-root"
    elif not f["ownerFenced"]:decision="park-path"
    elif f["custody"]=="torn" or f["commit"]=="torn" or f["snapshot"]=="invalid" or f["displaced"]=="unsupported" or f["target"]=="unknown":decision="park-path"
    elif f["commit"]=="valid":decision="retain-continue" if f["custody"]=="valid" and f["snapshot"]=="verified" and f["displaced"]=="verified" and f["target"]=="peer" else "park-path"
    elif f["custody"]=="valid" and f["snapshot"]!="verified":decision="park-path"
    elif f["displaced"]=="verified" and f["target"]=="absent":decision="restore-no-replace"
    elif f["displaced"]=="verified" and f["target"]=="retained":decision="record-restored"
    elif f["displaced"]=="absent" and f["target"]=="original" and f["unmovedProved"] and f["custody"]=="missing":decision="record-cancel"
    else:decision="park-path"
    return {"decision":decision,"scope":SCOPES[decision]}

def main():
    """🧪 Run fixture and malformed-observation cases without filesystem mutations."""
    cases=json.loads((Path(__file__).parent/"custody-recovery-v1.cases.json").read_text())["cases"]
    for row in cases:assert classify(row["facts"])==row["expected"],row["id"]
    for bad in (None,{}, {**cases[0]["facts"],"rootPinned":1}, {**cases[0]["facts"],"target":"invalid"}):assert classify(bad)=={"decision":"park-root","scope":"root"}
    print(f"Python custody classifier: {len(cases)} fixture cases and 4 malformed observations passed")
if __name__=="__main__":main()
