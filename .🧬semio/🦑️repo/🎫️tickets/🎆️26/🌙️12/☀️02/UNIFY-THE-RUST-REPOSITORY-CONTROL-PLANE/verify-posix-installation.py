from hashlib import sha256
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

binary, scratch, source = map(lambda value: Path(value).resolve(), sys.argv[1:])
load = lambda file: json.loads((source / file).read_bytes())
fixture = load("🧫️fixtures/🔣️.json")
protocol = load("🧬️schema/🧬️generation.json")["$defs"]["Protocol"]["const"]
profile_policy = load("🧬️schema/🔣️.json")["$defs"]["Protocol"]["const"]
prototype = [str(binary), protocol["publishFlag"], sha256(binary.read_bytes()).hexdigest(), "prototype"]
with tempfile.TemporaryDirectory(prefix="u'", dir=scratch) as root:
    home = Path(root)
    directory = str(home / ".local/bin")
    profile = home / ".profile"
    user = b': "# >>> semio native repo PATH"\n: "# <<< semio native repo PATH"\n'
    profile.write_bytes(user)
    profile.chmod(0o640)
    invocation = {
        "version": 1,
        "policy": {"version": 1, "owner": "POSIX private installer proof", "maximumElapsedMilliseconds": 0},
        "capabilities": {},
        "deadlineEpochMilliseconds": None,
    }
    environment = dict(os.environ, HOME=root, SEMIO_SCRIPT_PROCESS_INVOCATION=json.dumps(invocation))
    environment.pop("XDG_DATA_HOME", None)
    environment.pop("SEMIO_WORKSPACE_ROOT", None)

    def publish(*flags, env=None, accepted=True):
        result = subprocess.run(prototype + list(flags), capture_output=True, env=environment if env is None else env, text=True)
        assert result.returncode == (0 if accepted else 2), result
        return result

    flag = protocol["userPathFlag"]
    publish()
    assert profile.read_bytes() == user
    assert not (home / ".bashrc").exists()
    assert (home / ".local/bin/repo").is_file()
    publish(flag)
    installed = profile.read_bytes()
    facts = profile.stat()
    assert installed.startswith(user)
    assert installed.splitlines().count(b"# >>> semio native repo PATH") == 1
    assert facts.st_mode & 0o777 == 0o640
    assert all((home / path).is_file() for path in profile_policy["shellProfiles"] if path not in profile_policy["existingShellProfiles"])
    assert all(not (home / path).exists() for path in profile_policy["existingShellProfiles"])
    publish(flag)
    assert profile.read_bytes() == installed
    assert (profile.stat().st_ino, profile.stat().st_mtime_ns) == (facts.st_ino, facts.st_mtime_ns)
    assert "Exact installation inputs required" in publish(flag, flag, accepted=False).stderr
    invocation["deadlineEpochMilliseconds"] = 1
    expired = dict(environment, SEMIO_SCRIPT_PROCESS_INVOCATION=json.dumps(invocation))
    assert "Original installer invocation required" in publish(flag, env=expired, accepted=False).stderr
    assert profile.read_bytes() == installed
    assert not list(home.glob(".semio-repo-path-*"))
    with sqlite3.connect(":memory:") as db:
        for row in fixture["pathCases"]:
            adapt = lambda value: value.replace("/home/a'b/.local/bin", directory)
            components = list(map(adapt, row["components"]))
            shell = '. "$HOME/.profile"; . "$HOME/.profile"; printf "%s" "$PATH"'
            actual = subprocess.check_output(["/bin/sh", "-ec", shell], env=dict(environment, PATH=":".join(components)), text=True)
            oracle, = db.execute("SELECT ?1||coalesce((SELECT ':'||group_concat(value,':') FROM (SELECT value FROM json_each(?2) WHERE value<>?1 ORDER BY key)),'')", (directory, json.dumps(components))).fetchone()
            assert actual == adapt(row["expected"]) == oracle, (actual, oracle, row)
    print(f"{len(fixture['pathCases'])} system shell and SQLite cases passed. Private native publish, idempotency, exact qualifier and expiry passed.")
