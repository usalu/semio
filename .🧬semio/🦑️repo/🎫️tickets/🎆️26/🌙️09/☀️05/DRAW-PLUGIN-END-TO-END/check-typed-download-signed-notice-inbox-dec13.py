"""🧪 Exercise the actual Shell notice inbox and defer until exact mounted presentation."""
from pathlib import Path
import subprocess
from tempfile import TemporaryDirectory

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
source = (ticket / "typed-download-signed-notice-inbox-dec13.ts").read_text()
source = "\n".join(line for line in source.splitlines() if not line.startswith("import ")) + "\n"
with TemporaryDirectory(prefix="notice-", dir=generated) as scratch:
    root = Path(scratch)
    (root / "notice.ts").write_text("const decodeBrowserActorHostEffectsV1 = (effects: unknown[]) => effects;\n" + source)
    (root / "notice.test.ts").write_bytes((ticket / "typed-download-signed-notice-inbox-dec13.test.ts").read_bytes())
    subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", "test", "./notice.test.ts"], cwd=root, check=True)
