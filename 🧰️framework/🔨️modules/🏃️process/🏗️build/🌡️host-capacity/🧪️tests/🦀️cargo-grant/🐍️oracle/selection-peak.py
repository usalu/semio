"""Oracle of the Cargo run peak: a subcommand that compiles no unit has its measured peak, a compiling one has none because its units are priced when they are due."""
import json,sys

def unitless_peak(measured,subcommand):
    return measured if subcommand=="fetch" else None

for row in json.load(open(sys.argv[1]))["cases"]:
    assert unitless_peak(row.get("measured"),row.get("subcommand"))==row.get("expected"),row["name"]
print("ok")
