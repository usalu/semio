from pathlib import Path
import runpy, socket
policy=runpy.run_path(str(Path(__file__).with_name("hub-held-cut-second-dec17.py")))
check=policy["ensure_ports"]
with socket.socket() as held:
 held.bind(("127.0.0.1",0)); held.listen(); port=held.getsockname()[1]
 try: check((port,))
 except OSError: pass
 else: raise AssertionError("occupied port accepted")
check((port,))
print("extra port guard passed")
