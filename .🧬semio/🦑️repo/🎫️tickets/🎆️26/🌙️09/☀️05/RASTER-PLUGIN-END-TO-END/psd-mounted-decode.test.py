"""🧪 Ensure the installed PSD acceptance decoder enforces its neutral contract in optimized Python."""
import subprocess
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
decoder = ticket / "psd-mounted-decode.py"
builder = ticket / "psd-mounted-input.py"
python = ["repo", "tools", "exec", "--light", "python", "--"]

def check(path, edited, required_error=None):
    command = [*python, "-O", str(decoder), str(path)]
    if edited:
        command.append("--edited")
    result = subprocess.run(command, capture_output=True, text=True)
    if required_error is None:
        if result.returncode or "visibility validated" not in result.stdout:
            raise SystemExit(result.stdout + result.stderr)
    elif not result.returncode or required_error not in result.stderr:
        raise SystemExit(f"Invalid PSD accepted or wrong error: {result.stdout}{result.stderr}")

with tempfile.TemporaryDirectory(prefix="psd-proof-", dir=generated) as work:
    initial = Path(work) / "initial"
    changed = Path(work) / "changed"
    for folder, options in [(initial, []), (changed, ["--edited"])]:
        subprocess.run([*python, str(builder), str(folder), *options], check=True, stdout=subprocess.DEVNULL)
    original = initial / "psd-mounted-acceptance.psd"
    edited = changed / "psd-mounted-acceptance.psd"
    check(original, False)
    check(edited, True)
    check(original, True, "masked-layer visibility")
    check(edited, False, "masked-layer visibility")
    data = edited.read_bytes()
    corrupt = changed / "wrong-merged.psd"
    corrupt.write_bytes(data[:-1] + bytes([data[-1] ^ 1]))
    check(corrupt, True, "merged pixels differ")
    malformed = changed / "psd-mounted-refusal.psd"
    check(malformed, True, "section extends beyond the file")
print("Optimized decoder accepted both exact fixture states and refused four mismatched inputs")
