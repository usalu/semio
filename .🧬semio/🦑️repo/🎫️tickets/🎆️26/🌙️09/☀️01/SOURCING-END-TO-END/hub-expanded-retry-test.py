from pathlib import Path
import os, runpy, socket
here = Path(__file__).parent
policy = runpy.run_path(str(here / "hub-expanded-retry.py"))
ensure = policy["ensure_previous"]
root = here / "🗑️generated/hub-retry-guard-fixture"
root.mkdir(parents=True, exist_ok=True)
a, b = root / "a", root / "b"
for path, code in ((a, 130), (b, 75)):
 path.mkdir(exist_ok=True)
 (path / "owner.pid").write_text("99999999")
 (path / "owner.exit").write_text(str(code))
with socket.socket() as listener:
 listener.bind(("127.0.0.1", 0)); listener.listen(); port = listener.getsockname()[1]
 try: ensure(((a, 130), (b, 75)), port)
 except RuntimeError as error: assert str(error) == "Hub port occupied"
 else: raise AssertionError("occupied port accepted")
ensure(((a, 130), (b, 75)), port)
(b / "owner.exit").write_text("130")
try: ensure(((a, 130), (b, 75)), port)
except RuntimeError as error: assert str(error) == "previous owner exit mismatch"
else: raise AssertionError("wrong exit accepted")
(b / "owner.exit").write_text("75")
(a / "owner.pid").write_text(str(os.getpid()))
try: ensure(((a, 130), (b, 75)), port)
except RuntimeError as error: assert str(error) == "previous owner still exists"
else: raise AssertionError("live owner accepted")
print("retry guard fixture passed")
