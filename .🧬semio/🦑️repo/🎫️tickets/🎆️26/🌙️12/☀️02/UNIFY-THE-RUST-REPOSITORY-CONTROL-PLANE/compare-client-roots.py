"""📍 Compare allocations and public replies after negotiating a real stdio client root."""
import json
from pathlib import Path
import subprocess
import sys

def run(binary, rows):
    with subprocess.Popen([binary], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as peer:
        def send(**frame):
            peer.stdin.write(json.dumps({"jsonrpc": "2.0", **frame}) + "\n")
            peer.stdin.flush()
        send(id=0, method="initialize", params={"protocolVersion":"2025-11-25","capabilities":{"roots":{"listChanged":True}},"clientInfo":{"name":"benchmark","version":"1"}})
        assert "result" in json.loads(peer.stdout.readline())
        send(method="notifications/initialized")
        request = json.loads(peer.stdout.readline())
        assert request["method"] == "roots/list"
        send(id=request["id"], result={"roots":[{"uri":"file:///workspace-a"}]})
        send(id=request["id"], method="ping", params={"rows":rows})
        response = peer.stdout.readline()
        assert json.loads(response) == {"jsonrpc":"2.0","id":request["id"],"result":{}}
        peer.stdin.close()
        assert peer.wait(timeout=15) == 0
        calls, size = map(int, peer.stderr.read().split())
        return response, calls, size

def main():
    rows = [{"index":index,"label":"worker-"+str(index)} for index in range(5000)]
    samples = []
    for binary in sys.argv[1:]:
        empty, full = run(binary, []), run(binary, rows)
        assert full[0] == empty[0]
        samples.append((full[0], full[1]-empty[1], full[2]-empty[2]))
    assert samples[0][0] == samples[1][0]
    assert samples[1][1] < samples[0][1] and samples[1][2] < samples[0][2]
    print(json.dumps({"rows":len(rows),"before":samples[0][1:],"after":samples[1][1:]}))

if __name__ == "__main__":
    main()
