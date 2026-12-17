"""📜 Read persisted Win32 ACLs independently from the Rust/Bun private-directory ports."""
import argparse
import ctypes
from ctypes import wintypes as w
import json
import os
from pathlib import Path
import re

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("directory", type=Path, help="A disposable run directory created by either owner")
args = parser.parse_args()
if os.name != "nt":
    parser.error("This ACL oracle requires Windows.")

p = ctypes.c_void_p
u16p = ctypes.POINTER(ctypes.c_ushort)
pw = ctypes.POINTER(w.ULONG)
pp = ctypes.POINTER(p)
kernel = ctypes.WinDLL("kernel32", use_last_error=True)
security = ctypes.WinDLL("advapi32", use_last_error=True)


def bind(dll, name, returns, *parameters):
    fn = getattr(dll, name)
    fn.restype = returns
    fn.argtypes = parameters
    return fn


current = bind(kernel, "GetCurrentProcess", w.HANDLE)
close = bind(kernel, "CloseHandle", w.BOOL, w.HANDLE)
free = bind(kernel, "LocalFree", p, p)
open_token = bind(security, "OpenProcessToken", w.BOOL, w.HANDLE, w.DWORD, ctypes.POINTER(w.HANDLE))
token_info = bind(security, "GetTokenInformation", w.BOOL, w.HANDLE, ctypes.c_int, p, w.DWORD, pw)
sid_text = bind(security, "ConvertSidToStringSidW", w.BOOL, p, pp)
parse_sid = bind(security, "ConvertStringSidToSidW", w.BOOL, w.LPCWSTR, pp)
named_security = bind(security, "GetNamedSecurityInfoW", w.DWORD, w.LPCWSTR, w.DWORD, w.DWORD,
                      pp, pp, pp, pp, pp)
to_sddl = bind(security, "ConvertSecurityDescriptorToStringSecurityDescriptorW", w.BOOL,
               p, w.DWORD, w.DWORD, pp, pw)


def require(ok):
    if not ok:
        raise ctypes.WinError(ctypes.get_last_error())


def token_user():
    token, count = w.HANDLE(), w.DWORD()
    require(open_token(current(), 8, ctypes.byref(token)))
    try:
        token_info(token, 1, None, 0, ctypes.byref(count))
        assert 8 <= count.value <= 4096
        storage, text = ctypes.create_string_buffer(count.value), p()
        require(token_info(token, 1, storage, count, ctypes.byref(count)))
        require(sid_text(p.from_buffer(storage), ctypes.byref(text)))
        try:
            return ctypes.wstring_at(text).upper()
        finally:
            free(text)
    finally:
        close(token)


owner = token_user()


def canonical(sid):
    binary, text = p(), p()
    require(parse_sid(sid, ctypes.byref(binary)))
    try:
        require(sid_text(binary, ctypes.byref(text)))
        try:
            return ctypes.wstring_at(text).upper()
        finally:
            free(text)
    finally:
        free(binary)


def descriptor(path):
    data = p()
    status = named_security(str(path), 1, 5, None, None, None, None, ctypes.byref(data))
    if status:
        raise ctypes.WinError(status)
    try:
        text = p()
        require(to_sddl(data, 1, 5, ctypes.byref(text), None))
        try:
            value = ctypes.wstring_at(text).upper()
        finally:
            free(text)
    finally:
        free(data)
    literal_owner, acl = value.removeprefix("O:").split("D:", 1)
    expected = frozenset(("OI", "CI")) if path.is_dir() else frozenset()
    flags, body = acl.split("(", 1)
    aces = re.findall(r"\(([^()]*)\)", "(" + body)
    assert canonical(literal_owner) == owner and len(aces) == 1, path
    kind, inherit, rights, object_guid, target_guid, trustee = aces[0].split(";")
    assert kind == "A" and rights in ("FA", "0X1F01FF"), path
    assert not (object_guid or target_guid) and canonical(trustee) == owner, path
    assert frozenset(re.findall(r"..", inherit)) == expected, path
    assert "P" in flags, path
    return {"owner": True, "protected": True, "allows": 1, "inheritsToChildren": bool(expected)}


run = args.directory.resolve(strict=True)
print(json.dumps({entry.name: descriptor(entry) for entry in (run, run / "run.json", run / "output.log")}))
