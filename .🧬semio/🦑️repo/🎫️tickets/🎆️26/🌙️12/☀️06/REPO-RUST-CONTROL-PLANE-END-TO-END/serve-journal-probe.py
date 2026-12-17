"""Compile the native journal laws with the release lane's pinned Serde artifacts."""

from pathlib import Path
import json
import subprocess
import sys
import tempfile


def main():
    release = Path(sys.argv[1]).resolve(strict=True)
    package = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve")
    source = (package / "🧮️core/🦀️.rs").absolute()
    rustc = ["repo", "tools", "exec", "--light", "rustc", "--"]
    serde_json, = (release / "serde_json" / "9db9348e9d927d46" / "out").glob("libserde_json-ad43fdec3d048da9.rmeta")
    manifest = json.loads(serde_json.with_suffix(".rmeta.semio-deps").read_bytes())
    core, = [name for name, _ in manifest["dependencies"] if name.startswith("serde_core-")]
    serde = next(
        meta.with_suffix("")
        for meta in (release / "serde").glob("*/out/libserde-*.rmeta.semio-deps")
        if any(name == core for name, _ in json.loads(meta.read_bytes())["dependencies"])
    )
    ticket = Path(__file__).parent
    with tempfile.TemporaryDirectory(dir=ticket / "🗑️generated", prefix="serve-law-") as directory:
        stage = Path(directory)
        wrapper = stage / "serve.rs"
        driver = ticket / "serve-journal-probe.rs"
        wrapper.write_text(f'#[path = r#"{source}"#]\nmod journal;\n' + driver.read_text(encoding="utf-8"), encoding="utf-8")
        binary = stage / "serve-laws"
        names = {"serde", "serde_core", "serde_derive", "serde_json", "memchr", "itoa", "zmij",
                 "proc-macro2", "quote", "syn", "unicode-ident"}
        search = sorted({out for name in names for out in (release / name).glob("*/out")})
        deps = {"serde": serde, "serde_json": serde_json}
        extern = [part for key, path in deps.items() for artifact in (path, path.with_suffix(".rlib"))
                  for part in ("--extern", f"{key}={artifact}")]
        common = [*rustc, "--edition=2021",
                  *(value for out in search for value in ("-L", f"dependency={out}")),
                  *extern, str(wrapper), "-o", str(binary)]
        subprocess.run([*common, "--test"], check=True)
        subprocess.run([binary, "--nocapture"], check=True)
        subprocess.run(common, check=True)

        fixture = json.loads((package / "🧪️tests/🧫️fixtures/journal-read.json").read_bytes())
        log_path = stage / "output.log"
        log_path.write_bytes(fixture["log"].encode())
        def line(event):
            if isinstance(event, str):
                return event
            if event.get("logFile") == "{log}":
                event = dict(event, logFile=str(log_path))
            return json.dumps(event)
        (stage / "events.jsonl").write_text("\n".join(map(line, fixture["journal"])) + "\n", encoding="utf-8")
        (stage / "heartbeat").write_text(str(fixture["heartbeatAtMs"]), encoding="utf-8")
        reply = subprocess.check_output(
            [binary, stage, str(fixture["nowMs"]), str(fixture["supervisorPid"])],
            encoding="utf-8",
        )
        report = json.loads(reply)
        assert {field: report[field] for field in fixture["expect"]} == fixture["expect"]
        print("Native serve journal and log status matched the physical fixture.")


if __name__ == "__main__":
    main()
