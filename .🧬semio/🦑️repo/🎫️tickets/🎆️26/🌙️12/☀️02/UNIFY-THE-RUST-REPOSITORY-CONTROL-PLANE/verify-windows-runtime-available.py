"""🪟 Identify local Windows execution prerequisites and the enrolled worker result."""
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
route = generated / "routes"
signed = Path(sys.argv[1]).resolve(strict=True)
assert signed.parent == route
observations = [json.loads(row) for row in signed.read_text().splitlines()]
eligible, windows, scheduler, capability = observations
assert capability["signedCapabilities"] and capability["executionAdvertised"]
assert isinstance(eligible["readyWindowsWorkers"], list) and isinstance(scheduler["schedulerWindowsWorkers"], list)

home = Path.home()
locations = [
    home / "Downloads", home / "Virtual Machines.localized", home / "Parallels",
    home / "VirtualBox VMs", home / "Library/Containers/com.utmapp.UTM/Data/Documents",
    home / "Library/Group Containers/4C6364ACXT.com.parallels.desktop.console/Shared/Virtual Machines",
    home / ".lume", home / ".tart", Path.cwd() / ".cache", generated,
]
image_suffixes = {".iso", ".esd", ".wim", ".vhd", ".vhdx", ".qcow2", ".vmdk",
                  ".hdd", ".utm", ".pvm", ".pvs", ".vmx", ".vbox"}
images = []
errors = []
for location in locations:
    if not location.is_dir():
        continue
    for folder, directories, files in os.walk(location, onerror=lambda error: errors.append(str(error))):
        directories[:] = [name for name in directories if name not in {".git", "node_modules", "deps"}]
        images.extend(str(Path(folder) / name) for name in directories + files if Path(name).suffix.lower() in image_suffixes)
programs = ("qemu-system-aarch64", "qemu-system-x86_64", "vfkit", "utmctl", "prlctl",
            "VBoxManage", "vmrun", "wine", "wine64", "tart", "lume", "limactl", "docker")
applications = ("UTM.app", "VMware Fusion.app", "Parallels Desktop.app", "VirtualBox.app", "CrossOver.app")
apps = [str(root / name) for root in (Path("/Applications"), home / "Applications")
        for name in applications if (root / name).exists()]
running = subprocess.check_output(["/bin/ps", "-ax", "-o", "comm="], text=True, timeout=10)
active = sorted({line.strip() for line in running.splitlines()
                 if any(name in Path(line.strip()).name.lower() for name in
                        ("qemu-system", "vfkit", "prl_vm", "vmware-vmx", "virtualboxvm", "wine64"))})
record = {"machine": platform.machine(), "host": platform.system(), "directories": [str(path) for path in locations],
          "images": sorted(set(images)), "directoryErrors": errors, "commands": {name: shutil.which(name) for name in programs},
          "apps": apps, "runningVirtualizers": active,
          "retainedLinuxVirtualizer": (generated / "linux-guest/vfkit").is_file(),
          "physicalFreeBytes": shutil.disk_usage(generated).free, "signedObservation": str(signed),
          "enrollment": observations}
(route / "dashboard-windows-runtime-availability-0610.json").write_text(json.dumps(record, ensure_ascii=False, indent=2))
print(json.dumps({key: record[key] for key in ("machine", "host", "images", "directoryErrors", "apps",
                                              "runningVirtualizers", "physicalFreeBytes", "enrollment")}))
