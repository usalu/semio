"""🔒️ Independent neutral oracle for request classification; no real browser traffic."""
import json
from pathlib import Path
from urllib.parse import urlsplit

data=json.loads(Path(__file__).with_name("privacy-cases.json").read_text())
origin=urlsplit(data["origin"])
def classify(row):
    try:
        u=urlsplit(row["url"])
        if not u.scheme or u.username or u.password:
            return {"destination":"invalid","action":"unsafe"}
        if u.scheme in ("data","blob","about"):
            return {"destination":"local-resource","action":"safe" if row.get("channel","request")=="request" else "unsafe"}
        if u.scheme not in ("http","https","ws","wss") or not u.hostname:
            return {"destination":"invalid","action":"unsafe"}
        scheme={"ws":"http","wss":"https"}.get(u.scheme,u.scheme)
        port=u.port or (443 if scheme=="https" else 80)
        expected_port=origin.port or 80
        host=u.hostname.lower()
        same=scheme==origin.scheme and host==origin.hostname and port==expected_port
        local=host=="localhost" or host=="::1" or host.startswith("127.")
        destination="site" if same else "other-loopback" if local else "external"
        safe=row.get("channel","request")=="request" and row["method"] in ("GET","HEAD")
        return {"destination":destination,"action":"safe" if safe else "unsafe"}
    except ValueError:
        return {"destination":"invalid","action":"unsafe"}
for row in data["cases"]:
    assert classify(row)==row["expected"]
print(f'{len(data["cases"])} independent privacy vectors passed')
