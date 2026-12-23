"""📏️ One line of hub disk figures from records and single files only, without walking any folder tree: free space, swap, the content store's own usage record, fleet snapshots, attached images and the number of stage overlays. Usage: python3 -I hub-sizes-from-records.py"""
import glob
import json
import os
import shutil
import subprocess
import time

HOME = os.path.expanduser("~")


def allocated(paths):
    total = 0
    for path in paths:
        try:
            total += os.stat(path).st_blocks * 512
        except OSError:
            pass
    return total / 1e9


def content_store():
    try:
        with open(HOME + "/.cache/semio/cas/v1/usage.json") as file:
            record = json.load(file)
        return "%.1f GB (measured %s)" % (record["measuredBytes"] / 1e9, time.strftime("%H:%M", time.localtime(record["measuredAtMs"] / 1000)))
    except (OSError, KeyError, ValueError):
        return "no record"


print(time.strftime("%H:%M"),
      "free %.1f GiB |" % (shutil.disk_usage("/System/Volumes/Data").free / 2**30),
      subprocess.run(["sysctl", "-n", "vm.swapusage"], capture_output=True, text=True).stdout.split("  (")[0].strip(), "|",
      "content store", content_store(), "|",
      "fleet snapshots %.1f GB |" % allocated(glob.glob("/Users/Shared/semio-store/v1/snapshots/*/*.json")),
      "images %.1f GB |" % allocated(glob.glob(HOME + "/.l/*/x/*/fixed.dmg") + glob.glob(HOME + "/Documents/semio/.cache/b/g/fixed.dmg")),
      "overlays", sum(os.path.isdir(path) and not path.endswith(".real") for path in glob.glob(HOME + "/.l/*/st-*")))
