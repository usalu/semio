import base64,codecs,json,re,sys

def decode_base64(data):
    data=data.rstrip("=")
    if len(data)%4==1:
        data=data[:-1]
    return base64.b64decode(data+"="*((-len(data))%4))

def evaluate(nonce,case):
    decoder=codecs.getincrementaldecoder("utf-8-sig")("replace")
    chunks=[]
    offset=0
    fields={"version","nonce","index","offset","origin","data","last"}
    for index,frame in enumerate(case["frames"]):
        if not isinstance(frame,dict) or set(frame)!=fields:
            break
        if frame["version"]!=1 or frame["nonce"]!=nonce or type(frame["index"]) is not int or frame["index"]!=index or type(frame["offset"]) is not int or frame["offset"]!=offset or not isinstance(frame["origin"],str) or not frame["origin"] or not isinstance(frame["data"],str) or not re.fullmatch(r"[A-Za-z0-9+/]*={0,2}",frame["data"]) or type(frame["last"]) is not bool:
            break
        data=decode_base64(frame["data"])
        offset+=len(data)
        chunks.append(decoder.decode(data,False))
        if frame["last"]:
            break
    return {"streamed":"".join(chunks),"remainder":decoder.decode(decode_base64(case["rest"]),True),"bytes":offset}

fixture=json.load(sys.stdin)
assert fixture["version"]==1
result=[evaluate(fixture["nonce"],case) for case in fixture["cases"]]
assert result==[case["expected"] for case in fixture["cases"]],result
json.dump(result,sys.stdout,ensure_ascii=False)
