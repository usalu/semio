"""📣️ Independent model of the stale-write blocker reports: parses the log with `json`, folds per path, builds the summary, the detail and the blocker fingerprint with `re` and `hashlib`, printing one JSON document of the folded reports for the TypeScript tests to compare.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import datetime,hashlib,json,re,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["ReportPolicy"]["const"]
LOG=json.load(open(sys.argv[2],encoding="utf-8"))["log"]
STOP={"and","are","but","can","cannot","did","does","for","from","got","has","have","its","not","that","the","then","there","they","this","was","were","when","which","while","will","with","after","before","into","than"}
HEX=re.compile(r"^(?:[0-9a-f]{64})?$")

def fill(text,values):
    return re.sub(r"\{(\w+)\}",lambda m:str(values.get(m.group(1),"")),text)

def valid(row):
    side=lambda each:isinstance(each,dict) and isinstance(each.get("origin"),str) and isinstance(each.get("sha256"),str) and HEX.match(each["sha256"]) is not None
    return isinstance(row,dict) and row.get("version")==1 and isinstance(row.get("path"),str) and len(row["path"])>0 and side(row.get("loser")) and side(row.get("head")) and isinstance(row.get("atMs"),int) and not isinstance(row["atMs"],bool) and row["atMs"]>=0

def parse(text):
    rows=[]
    for line in text.split("\n"):
        if line=="":
            continue
        try:
            value=json.loads(line)
        except ValueError:
            continue
        if valid(value):
            rows.append(value)
    return rows[-POLICY["maximumRecords"]:]

def normalize(text):
    found=[token for token in re.split(r"[\W_]+",text.lower()) if len(token)>=3 and token not in STOP]
    return " ".join(sorted(set(found),key=lambda token:token.encode("utf-8")))

def fingerprint(category,area,text):
    return hashlib.sha256(f"{category}\n{normalize(area)}\n{normalize(text)}".encode("utf-8")).hexdigest()

def iso(ms):
    return datetime.datetime.fromtimestamp(ms/1000,datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%S.")+f"{ms%1000:03d}Z"

def report(path,rows):
    texts=POLICY["texts"]
    lines=[]
    for row in rows[-POLICY["maximumDetailRecords"]:]:
        values={"atIso":iso(row["atMs"]),"loser":row["loser"]["sha256"] or "-","loserOrigin":row["loser"]["origin"] or "-","head":row["head"]["sha256"] or "-","headOrigin":row["head"]["origin"] or "-"}
        lines.append(fill(texts["line"]["en"],values)+" / "+fill(texts["line"]["de"],values))
    values={"path":path,"lost":POLICY["lostPath"]}
    headline=fill(texts["headline"]["en"],values)+" / "+fill(texts["headline"]["de"],values)
    summary=fill(texts["summary"],{"path":path})
    return {"path":path,"count":len(rows),"summary":summary,"detail":"\n".join([headline]+lines),"fingerprint":fingerprint(POLICY["category"],POLICY["area"],summary)}

folded={}
for row in parse(LOG):
    folded.setdefault(row["path"],[]).append(row)
print(json.dumps({"reports":[report(path,rows) for path,rows in folded.items()]},ensure_ascii=False))
