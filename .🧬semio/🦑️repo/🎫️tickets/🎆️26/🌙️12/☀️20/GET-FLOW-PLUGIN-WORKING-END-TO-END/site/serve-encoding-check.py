"""🌐️ Checks the receipt-pinned loopback's raw HTTP representations."""
from gzip import decompress
from hashlib import sha256
from http.client import HTTPConnection
from json import loads
from pathlib import Path
from sys import argv
from urllib.parse import urlsplit

origin = urlsplit(argv[1])
cases = loads(Path(__file__).with_name("candidate-server-encoding.json").read_text())
body = b"<p>Flow</p>"
tags = {}
for case in cases:
    client = HTTPConnection(origin.hostname, origin.port, timeout=5)
    client.request("GET", "/", headers={"Accept-Encoding": case["accept"]})
    response = client.getresponse()
    wire = response.read()
    assert response.status == 200 and response.getheader("Vary") == "Accept-Encoding"
    assert response.getheader("Content-Encoding") == case["encoding"]
    assert (decompress(wire) if case["encoding"] == "gzip" else wire) == body
    tag = response.getheader("ETag")
    assert tag == '"' + sha256(wire).hexdigest() + '"'
    assert len(wire) == int(response.getheader("Content-Length"))
    assert tags.setdefault(case["encoding"], tag) == tag
    client.close()

assert tags["gzip"] != tags[None]
client = HTTPConnection(origin.hostname, origin.port, timeout=5)
client.request("HEAD", "/", headers={"Accept-Encoding": "gzip"})
response = client.getresponse()
assert response.status == 200 and response.getheader("ETag") == tags["gzip"] and response.read() == b""
client.request("GET", "/", headers={"Accept-Encoding": "gzip;q=0, identity;q=0"})
response = client.getresponse()
assert response.status == 406 and response.getheader("Vary") == "Accept-Encoding" and response.read() == b""
client.close()
print(f"{len(cases)} raw HTTP variants, HEAD, and refusal passed")
