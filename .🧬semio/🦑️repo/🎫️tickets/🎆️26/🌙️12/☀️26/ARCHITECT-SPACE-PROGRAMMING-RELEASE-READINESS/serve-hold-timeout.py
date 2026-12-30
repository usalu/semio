"""🔍️ Independent argparse oracle for managed serve startup arguments."""
import argparse
import json
from pathlib import Path
from urllib.parse import urlparse

parser = argparse.ArgumentParser(exit_on_error=False)
parser.add_argument("--serve", required=True, type=urlparse)
parser.add_argument("--hub")
parser.add_argument("--variant")
parser.add_argument("--boot-timeout", type=int)
results = []
fixture = json.loads(Path(__file__).with_suffix(".json").read_text())
for row in fixture["cases"]:
    try:
        args = parser.parse_args(row["args"])
        value = {"port": args.serve.port or 80}
        if args.hub is not None:
            value["hubUrl"] = args.hub
        if args.variant is not None:
            value["variant"] = args.variant
        if args.boot_timeout is not None:
            if not 0 < args.boot_timeout <= (2**53 - 1) // 1000:
                raise ValueError("outside exact milliseconds domain")
            value["bootBoundMs"] = args.boot_timeout * 1000
        results.append(value)
    except (ValueError, argparse.ArgumentError):
        results.append(None)
print(json.dumps(results))
