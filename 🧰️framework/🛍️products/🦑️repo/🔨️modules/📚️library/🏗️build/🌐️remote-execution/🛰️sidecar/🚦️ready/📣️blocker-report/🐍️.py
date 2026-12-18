"""📣️ Independent model of the ready blocker summary and its blocker fingerprint: applies the declared rules with Python `re` and hashes with `hashlib`, printing one {summary, fingerprint} per vector.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import hashlib,json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))
STOP={"and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"}

def summary(line,code):
    text=line
    for rule in POLICY["summaryRules"]:
        text=re.sub(rule["pattern"],rule["replacement"],text)
    text=text.strip()[:POLICY["maximumSummaryCharacters"]].strip()
    return text or code

def cause(lines):
    rows=[row for row in reversed(lines) if row.strip()]
    match=lambda patterns,row:any(re.search(pattern,row) for pattern in patterns)
    return next((row for row in rows if match(POLICY["causePatterns"],row)),None) or next((row for row in rows if not match(POLICY["noisePatterns"],row)),None) or (rows[0] if rows else "")

def normalize(text):
    found=[token for token in re.split(r"[\W_]+",text.lower()) if len(token)>=3 and token not in STOP]
    return " ".join(sorted(set(found),key=lambda token:token.encode("utf-8")))

def fingerprint(category,area,text):
    return hashlib.sha256(f"{category}\n{normalize(area)}\n{normalize(text)}".encode("utf-8")).hexdigest()

rows=[]
for row in VECTORS["summaries"]:
    value=summary(row["line"],row["code"])
    rows.append({"summary":value,"fingerprint":fingerprint(POLICY["category"],f"{POLICY['areaPrefix']} native",value)})
causes=[summary(cause(row["lines"]),"stage-failed") for row in VECTORS["causes"]]
print(json.dumps({"summaries":rows,"causes":causes}))
