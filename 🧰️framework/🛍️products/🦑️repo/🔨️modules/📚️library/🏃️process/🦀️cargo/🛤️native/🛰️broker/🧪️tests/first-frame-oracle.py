import json
import pathlib
import socket
import threading

fixture = json.loads(pathlib.Path(__file__).with_name("first-frame.json").read_text())
closed = 0
for frame in fixture["unsupported"]:
    client, server = socket.socketpair()
    client.settimeout(2)
    def reject():
        with server:
            with server.makefile("rb") as reader:
                reader.readline()
    thread = threading.Thread(target=reject)
    thread.start()
    client.sendall((frame + "\n").encode())
    assert client.recv(1) == b""
    closed += 1
    client.close()
    thread.join(2)
    assert not thread.is_alive()
client, server = socket.socketpair()
client.sendall((json.dumps({"op": "admit"}) + "\n" + "\n".join(map(json.dumps, fixture["admittedTail"])) + "\n").encode())
with server.makefile("rb") as reader:
    assert json.loads(reader.readline())["op"] == "admit"
    tail = [json.loads(reader.readline()) for _ in fixture["admittedTail"]]
assert [row["op"] for row in tail] == ["heartbeat", "rss", "done"]
client.close()
server.close()
print(json.dumps({"closed": closed, "completed": sum(row["op"] == "done" for row in tail)}))
