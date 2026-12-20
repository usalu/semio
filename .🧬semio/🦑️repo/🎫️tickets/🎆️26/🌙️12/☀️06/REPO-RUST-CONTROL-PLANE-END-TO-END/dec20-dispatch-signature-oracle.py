import ctypes as ct
import json
import os
from pathlib import Path
import re
import subprocess
import sys

base = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
installation = base / "💻️client/🔌️mcp/📥️installation/🧬️generation/🚪️dispatch"
fixture = json.loads((installation / "🧪️tests/identity.json").read_text())
for row in fixture["cases"]:
    approved_transition = row["nextRelease"] and row["approvedNext"] and not row["approvedFirst"]
    expected = ("release" if not row["firstRelease"] else "stable") if row["nextRelease"] and (not row["firstRelease"] or approved_transition) else "keep"
    assert row["decision"] == expected, row["name"]
print(f"{len(fixture['cases'])} neutral promotion decisions agree")

if sys.platform != "darwin":
    raise SystemExit(0)

CF = ct.CDLL("/System/Library/Frameworks/CoreFoundation.framework/CoreFoundation")
OS = ct.CDLL("/System/Library/Frameworks/Security.framework/Security")
ref = ct.c_void_p
out = ct.POINTER(ref)

def bind(library, name, returns, *args):
    method = getattr(library, name)
    method.restype = returns
    method.argtypes = args
    return method

string = bind(CF, "CFStringCreateWithBytes", ref, ref, ct.c_char_p, ct.c_ssize_t, ct.c_uint32, ct.c_uint8)
url = bind(CF, "CFURLCreateFromFileSystemRepresentation", ref, ref, ct.c_char_p, ct.c_ssize_t, ct.c_uint8)
equal = bind(CF, "CFEqual", ct.c_uint8, ref, ref)
release = bind(CF, "CFRelease", None, ref)
requirement = bind(OS, "SecRequirementCreateWithString", ct.c_int32, ref, ct.c_uint32, out)
static = bind(OS, "SecStaticCodeCreateWithPath", ct.c_int32, ref, ct.c_uint32, out)
validate = bind(OS, "SecStaticCodeCheckValidity", ct.c_int32, ref, ct.c_uint32, ref)
designated = bind(OS, "SecCodeCopyDesignatedRequirement", ct.c_int32, ref, ct.c_uint32, out)
data = bind(OS, "SecRequirementCopyData", ct.c_int32, ref, ct.c_uint32, out)

def native(path, expression):
    refs = []
    def take(value):
        assert value
        refs.append(value)
        return value

    def get(api, *values):
        value = ref()
        assert api(*values, ct.byref(value)) == 0
        return take(value)

    try:
        text = expression.encode("utf-8")
        raw_path = os.fsencode(path)
        signed = get(static, take(url(None, raw_path, len(raw_path), 0)), 0)
        expected = get(requirement, take(string(None, text, len(text), 0x08000100, 0)), 0)
        if validate(signed, (1 << 0) | (1 << 4) | (1 << 29), expected) != 0:
            return False
        actual = get(designated, signed, 0)
        return bool(equal(get(data, expected, 0), get(data, actual, 0)))
    finally:
        for value in reversed(refs):
            release(value)

def codesign(path, *args):
    return subprocess.run(["/usr/bin/codesign", *args, str(path)], text=True, capture_output=True, timeout=20)

home = Path.home()
store = home / ".local/share/semio/repo"
installed = home / ".local/bin/repo"
generation = json.loads((store / "current.json").read_text())["generation"]
active = store / "g" / generation
machine_state = home / "Library/Application Support/semio/signing/identity.json"
pin = json.loads(machine_state.read_text())["sha1"]
assert re.fullmatch("[0-9a-f]{40}", pin)
for alias, path in (("public", installed), ("active-frontend", active / "repo"), ("active-dispatcher", active / "repo-dispatch")):
    details = codesign(path, "-d", "-r-", "-vv")
    assert details.returncode == 0
    line = next(row.strip("# ") for row in (details.stdout + details.stderr).splitlines() if row.lstrip("# ").startswith("designated => "))
    match = re.fullmatch(r'designated => identifier "tech.semio.repo" and certificate leaf = H"([a-fA-F0-9]{40})"', line)
    tests = [("machine", pin)]
    if match is not None and match[1].lower() != pin:
        tests.append(("declared-other", match[1].lower()))
    for kind, leaf in tests:
        expression = f'identifier "tech.semio.repo" and certificate leaf = H"{leaf}"'
        oracle = codesign(path, "--verify", "--strict", "--all-architectures", "-R=" + expression)
        exact_designation = match is not None and match[1].lower() == leaf
        expected = oracle.returncode == 0 and exact_designation
        actual = native(path, expression)
        assert actual == expected, (alias, kind, actual, expected)
        print(f"{alias} {kind}: Security and codesign agree on {actual}")
