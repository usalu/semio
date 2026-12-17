"""🧪 Exercise actual download ACK method against a controlled retained page."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
fixture = (ticket / "typed-download-ack-preflight-dec13.rs").read_text()
old = "wgpu-typed-download-transport-native-dispatch-dec13.zip"
new = "wgpu-typed-download-ack-preflight-dec13.zip"
with TemporaryDirectory(prefix="ack-", dir=generated) as scratch:
    scratch = Path(scratch)
    code = scratch / "ack.rs"
    binary = scratch / "ack"
    for archive_name in (old, new):
        with ZipFile(generated / archive_name) as archive:
            path, = [name for name in archive.namelist() if name.endswith("/🧾️typed-operation-results/🦀️.rs")]
            source = archive.read(path).decode()
        method = source.split("    pub fn acknowledge_typed_operation_result", 1)[1].split("\n    ///", 1)[0]
        code.write_text(fixture + "\nimpl MembersCtx {\n    pub fn acknowledge_typed_operation_result" + method + "}\n")
        subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024", "--test", str(code), "-o", str(binary)], check=True)
        result = subprocess.run([binary, "--nocapture"], text=True, capture_output=True)
        print(result.stdout)
        if archive_name == old:
            assert result.returncode != 0 and "reserved_terminal.as_ref().unwrap().1.is_none()" in result.stderr, result.stderr
        else:
            assert result.returncode == 0, result.stderr
