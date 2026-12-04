#!/usr/bin/env python3
"""🔒 Pin a grouped source-consumer contract until all controllers terminate."""
import json
import os
from pathlib import Path
import re
import signal
import sys
import time

TAG = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,40}\Z")
TERMINAL = re.compile(rb"[A-Za-z0-9][A-Za-z0-9._-]* status=(?:0|[1-9][0-9]*)\r?\n\Z")
cancelled = False

def cancel(_signal, _frame):
 global cancelled
 cancelled = True

def atomic(path, data):
 temporary = path.with_name(path.name + f".{os.getpid()}.tmp")
 try:
  temporary.write_bytes(data)
  os.replace(temporary, path)
 finally:
  temporary.unlink(missing_ok=True)

def consumers(data):
 tags = json.loads(data)
 if not isinstance(tags, list) or len(tags) != 3 or any(not isinstance(t, str) or not TAG.fullmatch(t) for t in tags) or len(set(tags)) != 3:
  raise ValueError("contract must contain three distinct portable controller tags")
 return tags

def main():
 action, contract, pin, *args = sys.argv[1:]
 contract, pin = Path(contract), Path(pin)
 if action == "pin":
  identity, group = args
  if not TAG.fullmatch(identity) or group != identity + "-browser": raise ValueError("group and identity do not match")
  data = contract.read_bytes(); consumers(data); atomic(pin, data)
  return 0
 if action != "wait": raise ValueError("unknown action")
 root, report, timeout = Path(args[0]), Path(args[1]), float(args[2])
 signal.signal(signal.SIGTERM, cancel); signal.signal(signal.SIGINT, cancel)
 status = "error"; pending = []; terminal_receipts = {}
 try:
  data = pin.read_bytes(); tags = consumers(data); deadline = time.monotonic() + timeout
  while True:
   if cancelled: status = "cancelled"; break
   try:
    if contract.read_bytes() != data: status = "contract-changed"; break
   except OSError:
    status = "contract-changed"; break
   pending = []
   terminal_receipts = {}
   for tag in tags:
    try: content = (root / f"{tag}-controller.status").read_bytes()
    except OSError: content = b""
    if TERMINAL.fullmatch(content):
     terminal_receipts[tag] = content.decode("ascii").rstrip("\r\n")
    else:
     pending.append(tag)
   if not pending: status = "complete"; break
   if time.monotonic() >= deadline: status = "timeout"; break
   print("Source custody awaiting: " + ", ".join(pending), flush=True)
   time.sleep(min(5, max(0, deadline - time.monotonic())))
 except (OSError, ValueError, json.JSONDecodeError) as error:
  print(error, file=sys.stderr)
 finally:
  consumers_passed = all(receipt == "complete status=0" for receipt in terminal_receipts.values()) if status == "complete" else None
  result = {"status": status, "pending": pending, "terminalReceipts": terminal_receipts, "consumersPassed": consumers_passed}
  atomic(report, (json.dumps(result) + "\n").encode())
 return 0 if status == "complete" else 1

if __name__ == "__main__":
 try: sys.exit(main())
 except (OSError, ValueError, json.JSONDecodeError) as error:
  print(error, file=sys.stderr); sys.exit(1)
