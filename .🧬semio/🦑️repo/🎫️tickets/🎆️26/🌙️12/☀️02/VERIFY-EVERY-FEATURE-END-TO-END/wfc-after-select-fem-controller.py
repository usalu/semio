from pathlib import Path
import ctypes
import json
import subprocess
import sys
import time

root = Path(__file__).resolve().parent
generated = root / "🗑️generated"
owner_id = 8248
owner_start = 1796375236437
build_log = "wfc-grid3d-after-select-fem-fresh.log"
accept_log = generated / "wfc-grid3d-after-select-fem-browser.log"

def processes():
    command = "Get-CimInstance Win32_Process | Select-Object ProcessId,ParentProcessId,CreationDate,Name,CommandLine | ConvertTo-Json -Compress"
    output = subprocess.check_output(["powershell", "-NoProfile", "-Command", command], encoding="utf-8-sig")
    value = json.loads(output)
    return value if isinstance(value, list) else [value]

kernel = ctypes.WinDLL("kernel32", use_last_error=True)
kernel.OpenProcess.argtypes = [ctypes.c_ulong, ctypes.c_int, ctypes.c_ulong]
kernel.OpenProcess.restype = ctypes.c_void_p
kernel.WaitForSingleObject.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
handle = kernel.OpenProcess(0x00100000, False, owner_id)
owner = next((p for p in processes() if p["ProcessId"] == owner_id), None)
if not handle or not owner:
    raise RuntimeError("The recorded FEM owner was not available for a verified handoff")
assert owner["Name"].lower() == "pwsh.exe"
assert str(owner_start) in owner["CreationDate"]
assert "fem-native-component-direct-select-current-retry.log" in owner["CommandLine"]
assert "semio-hub-fem-component" in owner["CommandLine"]
print(f"Waiting for verified FEM owner {owner_id}, creation {owner_start}", flush=True)
if kernel.WaitForSingleObject(handle, 0xffffffff) != 0:
    raise RuntimeError("FEM owner wait failed")
kernel.CloseHandle(handle)
time.sleep(2)
busy = [p for p in processes() if p["Name"].lower() in ("rustc.exe", "cargo.exe") and "g:\\t\\cwfg\\" in (p.get("CommandLine") or "").lower()]
if busy:
    raise RuntimeError("Warm lane still has compiler owners: " + repr([(p["ProcessId"], p["Name"]) for p in busy]))
print("FEM owner exited; warm lane compiler check passed", flush=True)
fem_log = generated / "fem-native-component-direct-select-current-retry.log"
assert fem_log.is_file() and fem_log.stat().st_size > 0
assert not (generated / build_log).exists()
assert not accept_log.exists()
runner = root / "wfc-work-grant-build.ps1"
build = subprocess.run(["powershell", "-NoProfile", "-File", str(runner), "-Resume", "-Package", "semio-hub-wfc-component", "-LogLeaf", build_log])
print(f"WFC build exit {build.returncode}", flush=True)
if build.returncode:
    sys.exit(build.returncode)
with accept_log.open("wb") as stream:
    acceptance = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--", str(root / "wfc-accept-grid3d-after-link.mjs"), build_log], stdout=stream, stderr=subprocess.STDOUT)
print(f"WFC browser acceptance exit {acceptance.returncode}; log {accept_log}", flush=True)
sys.exit(acceptance.returncode)
