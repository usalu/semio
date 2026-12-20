"""📣️ Independent model of the ready blocker summary, cause line and blocker fingerprint: applies the declared rules with Python `re` and hashes with `hashlib`, printing one {summary, fingerprint} per vector.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import hashlib,json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))
STOP={"and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"}

def plain(row):
    return re.sub(POLICY["ansi"],"",row)

def summary(line,code):
    text=line
    for rule in POLICY["summaryRules"]:
        text=re.sub(rule["pattern"],rule["replacement"],text)
    text=text.strip()[:POLICY["maximumSummaryCharacters"]].strip()
    return text or code

def cause(lines):
    rows=[row for row in (plain(line) for line in reversed(lines)) if row.strip()]
    match=lambda patterns,row:any(re.search(pattern,row) for pattern in patterns)
    index=next((i for i,row in enumerate(rows) if match(POLICY["causePatterns"],row)),None)
    if index is None:
        return next((row for row in rows if not match(POLICY["noisePatterns"],row)),None) or (rows[0] if rows else "")
    found=rows[index]
    if match(POLICY["umbrellaPatterns"],found):
        return next((row for row in rows[index+1:] if match(POLICY["causePatterns"],row) and not match(POLICY["umbrellaPatterns"],row) and not match(POLICY["opaquePatterns"],row)),found)
    if not match(POLICY["opaquePatterns"],found):
        return found
    return next((row for row in rows[index+1:] if not match(POLICY["noisePatterns"],row) and not match(POLICY["opaquePatterns"],row)),found)

def cause_line(lines,ending):
    rows=[row for row in (plain(line) for line in reversed(lines)) if row.strip()]
    match=lambda patterns,row:any(re.search(pattern,row) for pattern in patterns)
    if any(match(POLICY["causePatterns"],row) for row in rows):
        return None
    found=next((row for row in rows if not match(POLICY["noisePatterns"],row)),None)
    texts=POLICY["texts"]
    if found is not None:
        return texts["causeLog"].replace("{line}",found.strip()[:POLICY["maximumCauseCharacters"]])
    return texts["causeNone"]["en"].replace("{ending}",ending["en"])+" / "+texts["causeNone"]["de"].replace("{ending}",ending["de"])

def normalize(text):
    found=[token for token in re.split(r"[\W_]+",text.lower()) if len(token)>=3 and token not in STOP]
    return " ".join(sorted(set(found),key=lambda token:token.encode("utf-8")))

def fingerprint(category,area,text):
    return hashlib.sha256(f"{category}\n{normalize(area)}\n{normalize(text)}".encode("utf-8")).hexdigest()

rows=[]
for row in VECTORS["summaries"]:
    value=summary(row["line"],row["code"])
    rows.append({"summary":value,"fingerprint":fingerprint(POLICY["category"],POLICY["area"],value)})
causes=[summary(cause(row["lines"]),"stage-failed") for row in VECTORS["causes"]]
cause_lines=[cause_line(row["lines"],row["ending"]) for row in VECTORS["causeLines"]]
def fill(text,values):
    return re.sub(r"\{(\w+)\}",lambda m:str(values.get(m.group(1),"")),text)

def flux(row):
    texts=POLICY["inFlux"]["texts"]
    state="persisting" if row["persisting"] else "watching"
    values={"file":row["file"],"code":row["code"],"minutes":str(round(POLICY["inFlux"]["persistMilliseconds"]/60000))}
    summary=fill(texts["summary"][state],values)
    writer=row.get("writer")
    detail=fill(texts["detail"]["en"],{**values,"stage":row["stage"]})+" / "+fill(texts["detail"]["de"],{**values,"stage":row["stage"]})
    if writer is not None:
        detail+="\n"+fill(texts["writer"]["en"],{"origin":writer})+" / "+fill(texts["writer"]["de"],{"origin":writer})
    return {"summary":summary,"severity":POLICY["inFlux"]["severities"][state],"fingerprint":fingerprint(POLICY["category"],POLICY["area"],summary),"detail":detail}

def persisting(row):
    return row["firstSeenMs"] is not None and row["nowMs"]-row["firstSeenMs"]>=POLICY["inFlux"]["persistMilliseconds"]

def deferred(row):
    texts=POLICY["deferred"]["texts"]
    return {"summary":texts["summary"],"severity":POLICY["deferred"]["severity"],"fingerprint":fingerprint(POLICY["category"],POLICY["area"],texts["summary"]),"detail":fill(texts["detail"]["en"],{"stage":row["stage"]})+" / "+fill(texts["detail"]["de"],{"stage":row["stage"]})}

fluxes=[flux(row) for row in VECTORS["flux"]]
deferrals=[deferred(row) for row in VECTORS["deferred"]]
persists=[persisting(row) for row in VECTORS["persistence"]]
print(json.dumps({"summaries":rows,"causes":causes,"causeLines":cause_lines,"flux":fluxes,"deferred":deferrals,"persistence":persists}))
