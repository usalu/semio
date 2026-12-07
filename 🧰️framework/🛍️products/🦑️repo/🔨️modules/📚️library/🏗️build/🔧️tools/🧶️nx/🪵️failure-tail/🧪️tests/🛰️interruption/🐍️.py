"""🐍️ Independent oracle of the Nx interruption reading, written without sharing a line with the implementation (standard library only): maps an exit status to the signal it stands for (128 plus the signal number), reads the failed tasks of a transcript footer, decides which of them printed nothing under their own header and whether the run was interrupted from outside (a signal status and no failed task with own output). Prints one JSON object keyed by case id."""
import json
import re
import sys


def footer(lines):
    start = next((i for i, line in enumerate(lines) if re.match(r"^Failed tasks:\s*$", line)), None)
    if start is None:
        return None
    out = []
    for line in lines[start + 1:]:
        if line.startswith("- "):
            out.append(line[2:].strip())
        elif line.strip() == "" and not out:
            continue
        else:
            break
    return out or None


def silent(lines, failed):
    own = {task: [] for task in failed}
    current = None
    for line in lines:
        header = re.match(r"^(?:> |✖\s+)nx run (\S+)", line)
        if header:
            current = header.group(1)
            continue
        if re.match(r"^ NX ", line) or re.match(r"^(?:✔|✓)\s+nx run ", line):
            current = None
            continue
        if current in own and line.strip() and not re.match(r"^\[(?:script|phase)\] ", line):
            own[current].append(line)
    return [task for task in failed if not own[task]]


def main():
    policy = json.load(open(sys.argv[1], encoding="utf-8"))["definitions"]["Summary"]["const"]
    cases = json.load(open(sys.argv[2], encoding="utf-8"))
    signals = {int(key): value for key, value in policy["exitSignals"].items()}
    result = {}
    for row in cases["exitSignals"]:
        result["exit:" + str(row["code"])] = signals.get(row["code"])
    for row in cases["runs"]:
        lines = re.sub(r"\x1b\[[0-9;]*[A-Za-z]", "", row["tail"]).split("\n")
        failed = footer(lines)
        quiet = None if failed is None else silent(lines, failed)
        signal = signals.get(row["code"])
        result[row["id"]] = {"signal": signal, "silent": quiet, "interrupted": signal is not None and (quiet is None or len(quiet) == len(failed))}
    for row in cases["runSignals"]:
        codes = [int(code) for code in re.findall(r"\(exit status: (\d+)\)", row["tail"]) if int(code) in signals]
        result["signal:" + row["id"]] = signals[codes[-1]] if codes else signals.get(row["code"])
    print(json.dumps(result, ensure_ascii=False))


main()
