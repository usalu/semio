"""🔭️ Read-only census of attached disk images, APFS volumes and mounts, before and after a trial, and their difference."""
import json
import plistlib
import subprocess
import sys


def read(*command):
    return subprocess.run(command, capture_output=True, check=True, timeout=60).stdout


def census():
    rows = []
    for image in plistlib.loads(read("/usr/bin/hdiutil", "info", "-plist")).get("images", []):
        path = image.get("image-path", "?")
        for entity in image.get("system-entities", []):
            rows.append("image %s | %s | %s" % (path, entity.get("dev-entry", "?"), entity.get("mount-point", "-")))
    for container in plistlib.loads(read("/usr/sbin/diskutil", "apfs", "list", "-plist")).get("Containers", []):
        for volume in container.get("Volumes", []):
            rows.append("volume %s | %s | %s" % (container.get("ContainerReference", "?"), volume.get("DeviceIdentifier", "?"), volume.get("Name", "?")))
    for line in read("/sbin/mount").decode("utf-8", "replace").splitlines():
        rows.append("mount " + line)
    return sorted(rows)


def main(arguments):
    if len(arguments) == 2 and arguments[0] == "snapshot":
        rows = census()
        with open(arguments[1], "x", encoding="utf-8") as handle:
            json.dump(rows, handle, ensure_ascii=False, indent=1)
        print("\n".join(rows))
        return 0
    if len(arguments) == 3 and arguments[0] == "diff":
        before, after = (set(json.load(open(path, encoding="utf-8"))) for path in arguments[1:])
        for row in sorted(before - after):
            print("- " + row)
        for row in sorted(after - before):
            print("+ " + row)
        print("%d gone, %d new" % (len(before - after), len(after - before)))
        return 0 if before == after else 1
    print("usage: snapshot FILE | diff BEFORE AFTER", file=sys.stderr)
    return 2


sys.exit(main(sys.argv[1:]))
