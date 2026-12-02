from pathlib import Path
import subprocess, time
out = Path(__file__).parent / "🗑️generated" / "viewer-hub-rustc-command.txt"
for _ in range(300):
    rows = subprocess.run(["ps", "-ww", "-axo", "pid=,command="], capture_output=True, text=True, check=True).stdout.splitlines()
    for row in rows:
        if "--crate-name semio_hub_cad " in row and " --test " in row and "rustc" in row:
            out.write_text(row + "\n")
            print("captured hub test invocation", flush=True)
            raise SystemExit(0)
    time.sleep(1)
raise SystemExit("hub test rustc invocation not observed")
