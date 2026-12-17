import os, runpy, socket
from pathlib import Path
ensure = runpy.run_path(str(Path(__file__).with_name("hub-expanded-trace-successor.py")))["ensure_available"]
with socket.socket() as listener:
 listener.bind(("127.0.0.1", 0)); listener.listen(); port = listener.getsockname()[1]
 try: ensure(99999999, port)
 except RuntimeError as error: assert str(error) == "Hub port occupied"
 else: raise AssertionError("occupied port accepted")
 try: ensure(os.getpid(), port)
 except RuntimeError as error: assert str(error) == "previous owner still exists"
 else: raise AssertionError("live owner accepted")
ensure(99999999, port)
print("guard fixture passed")
