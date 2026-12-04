#!/usr/bin/env python3
"""🔩 Wait for Bridge capture before the locked Metal native suite."""
import os
from pathlib import Path
import subprocess
import time

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
generated = ticket / "🗑️generated"
(generated / "metal-native-locked-v4.claim").write_text(str(os.getpid()) + "\n")
while True:
    try:
        os.kill(29478, 0)
    except ProcessLookupError:
        break
    time.sleep(10)
command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "test", "--locked", "--manifest-path", "✏️s/🔌️plugins/🏭️process/🧩️extensions/🔩️metal/Cargo.toml", "-p", "semio-s-plugin-process-metal", "--lib"]
with (generated / "metal-native-locked-v4.log").open("x") as out:
    result = subprocess.run(command, cwd=root, env=os.environ | {"SEMIO_LANGUAGE": "en", "SEMIO_SOURCE_SNAPSHOT_MODE": "on", "SEMIO_SOURCE_SNAPSHOT_FRESH": "1"}, stdout=out, stderr=subprocess.STDOUT)
(generated / "metal-native-locked-v4.status").write_text(f"exit={result.returncode}\n")
raise SystemExit(result.returncode)
