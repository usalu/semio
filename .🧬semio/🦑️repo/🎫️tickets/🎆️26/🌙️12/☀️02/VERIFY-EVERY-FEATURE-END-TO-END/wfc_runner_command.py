from pathlib import Path
from shutil import which

def wfc_runner_command(runner: Path, log: str) -> list[str]:
    pwsh = which("pwsh")
    if pwsh is None:
        raise RuntimeError("PowerShell 7 is required to read the UTF-8 warm build launcher")
    return [pwsh, "-NoProfile", "-File", str(runner), "-Resume", "-Package", "semio-hub-wfc-component", "-LogLeaf", log]
