from pathlib import Path
import argparse, hashlib, importlib.util, json, os, re, sys, time

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location("native_family_census", Path(__file__).with_name("native-family-census.py"))
census = importlib.util.module_from_spec(spec)
spec.loader.exec_module(census)
INGRESS = re.compile(r"\[TRACE\] ui-doc ingress window=(\S+) generation=(\d+)(?:\s|$)")
SESSION = "[TRACE] wgpu-shell session example "
LIMIT = 64 * 1024 * 1024

def identity(source):
    info = os.fstat(source.fileno())
    return (info.st_dev, info.st_ino)

def same_log(source, path, expected):
    info = path.stat()
    if identity(source) != expected or (info.st_dev, info.st_ino) != expected:
        raise ValueError("diagnostic log identity changed")

def prefix_hash(source, start, end):
    if not 0 <= start < end or end - start > LIMIT:
        raise ValueError("diagnostic interval exceeds bounds")
    source.seek(start)
    digest = hashlib.sha256()
    remaining = end - start
    while remaining:
        data = source.read(min(remaining, 65536))
        if not data:
            raise ValueError("diagnostic log truncated")
        digest.update(data)
        remaining -= len(data)
    return digest.hexdigest()

def scan(source, start, stop):
    if not 0 <= start <= stop or stop - start > LIMIT:
        raise ValueError("diagnostic interval exceeds bounds")
    if start:
        source.seek(start - 1)
        if source.read(1) != b"\n":
            raise ValueError("session offset is not line-aligned")
    source.seek(start)
    entries = []
    end = start
    selected = False
    while source.tell() < stop:
        offset = source.tell()
        raw = source.readline(stop - offset)
        if not raw or not raw.endswith(b"\n"):
            break
        end = source.tell()
        line = raw.decode("utf-8", errors="replace")
        if offset == start and SESSION in line:
            try:
                selected = json.loads(line.split(SESSION, 1)[1])["exampleId"] == "house"
            except (ValueError, KeyError, TypeError):
                pass
        found = INGRESS.search(line)
        if found:
            entries.append((offset, found.group(1), int(found.group(2))))
    if not selected:
        raise ValueError("session offset must name the House selection line")
    return end, entries

def close_receipt(log, session, window, generation, surface):
    with log.open("rb") as source:
        ident = identity(source)
        same_log(source, log, ident)
        size = os.fstat(source.fileno()).st_size
        if not size:
            raise ValueError("diagnostic log is empty")
        source.seek(size - 1)
        if source.read(1) != b"\n":
            raise ValueError("wait for the partial log line to finish before recording close")
        end, entries = scan(source, session, size)
        if end != size:
            raise ValueError("close boundary is not a complete line")
        matches = [offset for offset, w, g in entries if w == window and g == generation]
        if not matches:
            raise ValueError("the selected initial World ingress was not observed before close")
        digest = prefix_hash(source, session, end)
        same_log(source, log, ident)
        if prefix_hash(source, session, end) != digest:
            raise ValueError("diagnostic prefix changed during close recording")
        return {"version": 1, "closedByOperator": True, "recordedAtNs": time.time_ns(), "log": str(log.resolve()),
                "device": ident[0], "inode": ident[1], "sessionByte": session, "closeByte": end,
                "initial": {"window": window, "generation": generation, "surface": surface, "firstIngressByte": matches[0]},
                "prefixSha256": digest}

def verify(log, receipt, reopened_window, reopened_generation, reopened_surface):
    if not isinstance(receipt, dict) or receipt.get("version") != 1 or receipt.get("closedByOperator") is not True or receipt.get("log") != str(log.resolve()):
        raise ValueError("close receipt does not identify this diagnostic log")
    try:
        initial = receipt["initial"]
        session, boundary = receipt["sessionByte"], receipt["closeByte"]
        ident = (receipt["device"], receipt["inode"])
        old = (initial["window"], initial["generation"])
        new = (reopened_window, reopened_generation)
        if old == new:
            raise ValueError("reopen must have a different window/generation pair")
        with log.open("rb") as source:
            same_log(source, log, ident)
            if prefix_hash(source, session, boundary) != receipt["prefixSha256"]:
                raise ValueError("the log prefix before the close boundary changed")
            size = os.fstat(source.fileno()).st_size
            if size < boundary:
                raise ValueError("the log was truncated below the close boundary")
            end, entries = scan(source, session, size)
            if end < boundary:
                raise ValueError("the close boundary is outside completed lines")
            before = [o for o, w, g in entries if o < boundary and (w, g) == old]
            after = [o for o, w, g in entries if o >= boundary and (w, g) == new]
            if not before or before[0] != initial["firstIngressByte"]:
                raise ValueError("initial World ingress does not match the close receipt")
            if not after:
                raise ValueError("the exact reopened World ingress has not appeared after close")
            post_digest = prefix_hash(source, boundary, end)
            first = census.inspect(census.bounded_log_lines(source, session, boundary), initial["surface"], old[0], old[1])
            def reopened_lines():
                yield next(census.bounded_log_lines(source, session, boundary))
                yield from census.bounded_log_lines(source, boundary, end)
            second = census.inspect(reopened_lines(), reopened_surface, new[0], new[1])
            same_log(source, log, ident)
            if prefix_hash(source, session, boundary) != receipt["prefixSha256"] or prefix_hash(source, boundary, end) != post_digest:
                raise ValueError("the log changed during verification")
    except (KeyError, TypeError) as error:
        raise ValueError("invalid close receipt") from error
    passed = all(result["censusPass"] and result["pageDrainPass"] for result in (first, second))
    return {"initial": {"window": old[0], "generation": old[1], "surface": initial["surface"], "ingressByte": before[0], "range": [session, boundary], "census": first},
            "reopened": {"window": new[0], "generation": new[1], "surface": reopened_surface, "ingressByte": after[0], "range": [boundary, end], "sessionByte": session, "census": second},
            "closeByte": boundary, "automaticChecksPass": passed, "nativeEndToEndPass": False,
            "manualChecks": ["confirm visible House and Plan", "confirm World window closed and reopened", "verify matching fresh host and model receipts"]}

def main():
    parser = argparse.ArgumentParser(description="Check exact World intervals around an operator-confirmed close; manual acceptance remains required.")
    sub = parser.add_subparsers(dest="action", required=True)
    mark = sub.add_parser("mark-close", help="Record the complete-line boundary immediately after visually confirming close")
    mark.add_argument("log", type=Path)
    mark.add_argument("--receipt", type=Path, required=True)
    mark.add_argument("--session-byte", type=int, required=True)
    mark.add_argument("--initial-window", required=True)
    mark.add_argument("--initial-generation", type=int, required=True)
    mark.add_argument("--initial-surface", required=True)
    mark.add_argument("--confirmed-closed", action="store_true", required=True)
    check = sub.add_parser("verify", help="Verify explicit initial and post-close reopened World identities")
    check.add_argument("log", type=Path)
    check.add_argument("--receipt", type=Path, required=True)
    check.add_argument("--reopened-window", required=True)
    check.add_argument("--reopened-generation", type=int, required=True)
    check.add_argument("--reopened-surface", required=True)
    args = parser.parse_args()
    try:
        if args.action == "mark-close":
            result = close_receipt(args.log, args.session_byte, args.initial_window, args.initial_generation, args.initial_surface)
            with args.receipt.open("x", encoding="utf-8") as output:
                json.dump(result, output, indent=2)
                output.write("\n")
            print(json.dumps(result, indent=2))
            return 0
        result = verify(args.log, json.loads(args.receipt.read_text()), args.reopened_window, args.reopened_generation, args.reopened_surface)
        print(json.dumps(result, indent=2))
        return 0 if result["automaticChecksPass"] else 1
    except (OSError, ValueError, json.JSONDecodeError) as error:
        parser.error(str(error))

if __name__ == "__main__":
    sys.exit(main())
