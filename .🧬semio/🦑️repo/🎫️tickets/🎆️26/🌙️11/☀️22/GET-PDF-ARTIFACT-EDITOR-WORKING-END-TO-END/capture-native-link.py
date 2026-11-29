"""🧷 Record the PDF snapshot test's linker invocation for a native retry after a terminated compiler."""
import json
from pathlib import Path
import shutil
import sys
import time

import psutil

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
target = generated / "native-target" / "lane-0"
destination = generated / ("transport-link" if sys.argv[1:] == ["--transport"] else "registered-link")
destination.mkdir(exist_ok=True)
until = time.monotonic() + 3600
while time.monotonic() < until:
    for process in psutil.process_iter(["name"]):
        try:
            if (process.info["name"] or "").removesuffix(".exe") != "rustc":
                continue
            command = process.cmdline()
            if "--crate-name" not in command:
                continue
            if command[command.index("--crate-name") + 1] != "semio_s_artifact_stdio_pdf_pdf_snapshot_value_tests":
                continue
            if "--test" not in command or str(target) not in command[command.index("--out-dir") + 1]:
                continue
            for child in process.children():
                if child.name().lower().removesuffix(".exe") not in {"clang", "cc", "gcc", "link", "lld-link", "rust-lld"}:
                    continue
                args = child.cmdline()
                if not args:
                    continue
                for i, arg in enumerate(args[1:], 1):
                    response = arg.startswith("@")
                    if not response and args[i - 1] != "-filelist" and Path(arg).name != "symbols.o":
                        continue
                    item = Path(arg[1:] if response else arg)
                    if item.is_file():
                        saved = destination / f"{i}-{item.name}"
                        shutil.copyfile(item, saved)
                        args[i] = ("@" if response else "") + str(saved)
                (destination / "command.json").write_text(json.dumps({"cwd": child.cwd(), "args": args}))
                print(f"Captured {child.name()} command with {len(args)} arguments", flush=True)
                sys.exit(0)
        except (psutil.NoSuchProcess, psutil.AccessDenied, ValueError, IndexError, FileNotFoundError):
            continue
    time.sleep(2)
sys.exit("No matching linker invocation observed")
