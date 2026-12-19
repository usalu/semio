"""✂️ Independent model of the well-formed text helpers: Python strings are code point sequences, so a cut cannot split a pair; the escape scan uses `re`. Prints {cuts, wellFormed} for the vectors.
@see ./🧪️vectors.json
"""
import json,re,sys
ESCAPE=re.compile(r"\\(?:u([0-9a-fA-F]{4})|.)",re.S)

def cut(text,maximum):
    return text[:maximum]

def lone_surrogate_escape(encoded):
    codes=[(m.start(),int(m.group(1),16) if m.group(1) else -1) for m in ESCAPE.finditer(encoded)]
    for index,(at,code) in enumerate(codes):
        if 0xD800<=code<=0xDBFF:
            following=codes[index+1] if index+1<len(codes) else None
            if following is None or following[0]!=at+6 or not 0xDC00<=following[1]<=0xDFFF:
                return at
        elif 0xDC00<=code<=0xDFFF:
            previous=codes[index-1] if index>0 else None
            if previous is None or previous[0]!=at-6 or not 0xD800<=previous[1]<=0xDBFF:
                return at
    return -1

if __name__=="__main__":
    vectors=json.load(open(sys.argv[1],encoding="utf-8"))
    print(json.dumps({"cuts":[cut(row["text"],row["maximum"]) for row in vectors["cuts"]],"wellFormed":[lone_surrogate_escape(row["encoded"])<0 for row in vectors["wellFormed"]]},ensure_ascii=False))
