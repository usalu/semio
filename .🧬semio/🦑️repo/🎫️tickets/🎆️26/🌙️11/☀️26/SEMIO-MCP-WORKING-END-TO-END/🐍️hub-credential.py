"""🔑 Mints a hub-bound gateway credential from a running dev hub (`repo run os-hub:dev --detach --wait-ready`), zero-touch: reads the hub's own local session broker record (0600, in its data root), asks it for a `developer` session, creates a private studio space as that human, delegates an `edit` agent in it, and writes the one-time credential `0600`.

Prints `export HUB_URL=… HUB_SPACE=… HUB_CREDENTIAL_FILE=…` for `🐍️probe-flow.py` (`eval "$(python3 🐍️hub-credential.py)"`).

Environment: `HUB_BROKER` (default `<repo>/.🧬semio/🌐hub/local-session-broker.json`), `HUB_ORIGIN` (the browser origin the hub admits, default `http://127.0.0.1:6066`).

Contracts: `📇️directory/🎫️local-session/🗄️broker/🧬️schema`, `🌎️hub/🔐️auth/🧬️schema/🔣️.json` (`CreateAgentDelegationRequestV1`), `🌎️hub/🚀️local-bootstrap/🧰️mcp-process-support` (`create-space`).
"""
import json, os, secrets, sys, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))


def post(url, body, token, origin=None):
    headers = {"content-type": "application/json", "authorization": f"Bearer {token}", **({"origin": origin} if origin else {})}
    with urllib.request.urlopen(urllib.request.Request(url, json.dumps(body).encode(), headers), timeout=30) as reply:
        return json.loads(reply.read() or b"{}")


def main():
    broker = json.load(open(os.environ.get("HUB_BROKER") or os.path.join(ROOT, ".🧬semio", "🌐hub", "local-session-broker.json")))
    origin = os.environ.get("HUB_ORIGIN", "http://127.0.0.1:6066")
    hub = broker["hubOrigin"]
    session = post(f"http://127.0.0.1:{broker['port']}/session", {"schema": "semio.hub.local-session-request/v1", "profileId": "developer"}, broker["secret"])["token"]
    created = post(f"{hub}/directory/commands", {"schema": "semio.directory.command-request.v1", "requestId": secrets.token_hex(16), "command": {"kind": "create-space", "name": "MCP Hub Flow", "spaceKind": "studio", "visibility": "private"}}, session, origin)
    space = next(event["body"]["spaceId"] for event in created["events"] if event["body"]["kind"] == "space.created")
    delegation = post(f"{hub}/auth/agent-delegations", {"schema": "semio.hub.auth.agent-delegation-create/v1", "spaceId": space, "agentLabel": "probe-flow", "audience": "edit", "ttlSecs": 86400}, session, origin)
    path = os.path.join(HERE, "🗑️generated", "hub-credential.json")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    fd = os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600)
    with os.fdopen(fd, "w") as out:
        json.dump({"schema": "semio.hub.agent-credential/v1", "hubOrigin": hub, "spaceId": space, "audience": "edit", "token": delegation["token"]}, out)
    print(f"export HUB_URL={hub} HUB_SPACE={space} HUB_CREDENTIAL_FILE={path}")


if __name__ == "__main__":
    main()
