import json,re,sys

TEXT=re.compile(r"ENOSPC|EDQUOT|no space left on device|database or disk is full|SQLITE_FULL|disk quota exceeded",re.I)

WINDOWS_CODES = frozenset({"ERROR_DISK_FULL", "ERROR_HANDLE_DISK_FULL"})
WINDOWS_MESSAGES = ("not enough space on the disk", "the disk is full", "nicht genügend speicherplatz auf dem datenträger")

def full(row,depth=4):
    if row is None or depth<0:return False
    if row.get("code") in ("ENOSPC","EDQUOT") or TEXT.search(row.get("code") or ""):return True
    if row.get("code") in WINDOWS_CODES:return True
    message = (row.get("message") or "").casefold()
    if TEXT.search(message) or any(phrase in message for phrase in WINDOWS_MESSAGES):return True
    return full(row.get("cause"),depth-1)

print(json.dumps([full(case) for case in json.load(sys.stdin.buffer)]))
