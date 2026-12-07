'''🧬 Qualifies the public Micromamba checksum route against real publication bytes.'''
import json
from pathlib import Path
import runpy
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
ticket = Path(__file__).resolve().parent
runtime = runpy.run_path(str(ticket / "verify-native-runtime-versions.py"))
proof, fixture, generated, root, state_alias, host, marker = (
    runtime[key] for key in ("proof", "fixture", "generated", "root", "state_alias", "host", "marker")
)
row = next(row for row in proof["table"]["tools"] if row["id"] == "micromamba")
declaration = json.loads((root / row["pin"]["file"]).read_bytes())["micromamba"]
version = declaration["version"]
asset = next(row for row in declaration["assets"] if row["platform"] + "-" + row["architecture"] == host)
suffix = Path("native/micromamba") / version / f"{host}-{asset['sha256'][:16]}" / "micromamba"
installed = root / ".cache/b/t/m" / suffix
digest_marker = b"tools.verify.native-digest.probe"


def confirm(locale, gate, env, status):
    result = proof["run"](locale, env, "micromamba")
    assert result.returncode == status and marker in result.stderr and b"door.runtime" not in result.stderr, (
        result.returncode, result.stdout, result.stderr[-5000:]
    )
    assert result.stderr.count(digest_marker) == 1
    assert b"tools.verify.native-version.probe" not in result.stderr
    if status == 0:
        assert row["setup"]["script"].encode() in result.stdout
        assert result.stdout.count(version.encode()) == 2
    else:
        assert b"The pinned micromamba is missing or differs from its pin" in result.stdout
    fixture.check_clean(gate, env)


def controls():
    checked = []
    with tempfile.TemporaryDirectory(prefix="mm-", dir=generated) as scratch:
        scratch = Path(scratch)
        scoped = scratch / "state"
        scoped.mkdir()
        state_alias.symlink_to(scoped, target_is_directory=True)
        try:
            dependency = scoped / "b/d/m"
            dependency.mkdir(parents=True)
            (dependency / "j").symlink_to((root / "node_modules").resolve().parent.parent, target_is_directory=True)
            path = state_alias / "b/t/m" / suffix
            path.parent.mkdir(parents=True)
            for locale in ("en", "de"):
                gate, env, _, _ = proof["prepare"](scratch / locale, locale)
                env["SEMIO_TOOL_MICROMAMBA"] = str(installed)
                confirm(locale, gate, env, 1)
                shutil.copyfile(installed, path)
                path.chmod(0o644)
                confirm(locale, gate, env, 0)
                with path.open("r+b") as altered:
                    first = altered.read(1)
                    altered.seek(0)
                    altered.write(bytes((first[0] ^ 1,)))
                confirm(locale, gate, env, 1)
                path.unlink()
                checked.append({"locale": locale, "observed": ["missing","matching non-executable bytes","content drift"]})
        finally:
            state_alias.unlink()
    print(json.dumps(checked, indent=2))


def installed_checks():
    with tempfile.TemporaryDirectory(prefix="mi-", dir=generated) as scratch:
        for locale in ("en", "de"):
            gate, env = fixture.prepare(Path(scratch) / locale, locale, True)
            env.pop("SEMIO_RUNTIME", None)
            confirm(locale, gate, env, 0)
            print(f"{locale} installed checksum verified")


if __name__ == "__main__":
    if "--installed-native" in sys.argv[4:]:
        installed_checks()
    else:
        controls()
