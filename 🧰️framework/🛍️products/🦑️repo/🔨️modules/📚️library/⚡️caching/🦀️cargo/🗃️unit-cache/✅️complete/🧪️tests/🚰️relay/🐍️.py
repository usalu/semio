"""🐍️ Independent model of the relay: CPython's incremental UTF-8 decoder over blocks of every size. Reads the fixture named by the first argument and prints, per vector, the hex of what is passed on."""
import codecs, json, sys

def octets(parts):
    return b"".join(part.encode("utf-8") if isinstance(part, str) else bytes.fromhex(part["hex"]) for part in parts)

def relayed(row, size):
    data = octets(row["input"])
    if not row["announce"]:
        return data
    decoder = codecs.getincrementaldecoder("utf-8")("replace")
    text = "".join(decoder.decode(data[start:start + size]) for start in range(0, len(data), size))
    return (text + decoder.decode(b"", True)).encode("utf-8")

rows = json.load(open(sys.argv[1], encoding="utf-8"))["vectors"]
results = [{relayed(row, size).hex() for size in range(1, len(octets(row["input"])) + 1)} for row in rows]
assert all(len(result) == 1 for result in results)
print(json.dumps([result.pop() for result in results]))
