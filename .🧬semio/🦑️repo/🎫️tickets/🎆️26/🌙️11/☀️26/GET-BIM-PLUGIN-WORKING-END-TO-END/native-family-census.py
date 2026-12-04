from pathlib import Path
import argparse, json, os, re, sys

def inspect_pages(events, window, requested_generation=None):
    lanes = {}
    pending = {}
    ready = set()
    errors = []
    for event in events:
        if event.get("window") != window or (requested_generation is not None and event.get("generation") != requested_generation):
            continue
        try:
            generation = event["generation"]
            if event["event"] == "ready":
                ready.add(generation)
                continue
            ready.discard(generation)
            lane = (generation, event["lane"], event["hash"])
            segment, page = event["segment"], event["page"]
            owner, digest = event["owner"], event["digest"]
            if not all(isinstance(value, str) and re.fullmatch(r"[0-9a-f]{16}", value) for value in (event["hash"], owner, digest)):
                raise ValueError("identity")
            state = lanes.setdefault(lane, {"segments": {}, "verified": False, "bytes": 0})
            segment_id = (segment, owner, digest, event["segmentBytes"])
            kind = event["event"]
            if kind == "request":
                if generation in pending or page < 1:
                    raise ValueError("overlapping request")
                segments = state["segments"]
                same_ordinal = [key for key in segments if key[0] == segment]
                if same_ordinal and segment_id not in same_ordinal:
                    raise ValueError("segment identity changed")
                if not same_ordinal and (segment != len(segments) or any(count != (key[3] + 131071) // 131072 for key, count in segments.items())):
                    raise ValueError("segment order")
                segment_state = segments.setdefault(segment_id, 0)
                if page != segment_state + 1:
                    raise ValueError("page order")
                pending[generation] = (lane, segment_id, page, False)
            elif kind == "page":
                if pending.get(generation) != (lane, segment_id, page, False) or event["bytes"] <= state["bytes"]:
                    raise ValueError("unrequested page")
                pending[generation] = (lane, segment_id, page, True)
                state["bytes"] = event["bytes"]
                state["segments"][segment_id] = page
            elif kind == "clear":
                previous = pending.get(generation)
                if not previous or previous[:2] != (lane, segment_id) or not previous[3] or page != 0:
                    raise ValueError("clear without verified page")
                del pending[generation]
            elif kind == "verified":
                if generation in pending or event["bytes"] != event["total"] or state["bytes"] != event["total"] or not state["segments"]:
                    raise ValueError("incomplete lane")
                if any(count != (key[3] + 131071) // 131072 for key, count in state["segments"].items()):
                    raise ValueError("incomplete segment")
                state["verified"] = True
            else:
                raise ValueError("unknown event")
        except (KeyError, TypeError, ValueError, ZeroDivisionError) as error:
            errors.append(str(error))
    verified = [key for key, state in lanes.items() if state["verified"] and key[0] in ready]
    return {"pageDrainPass": bool(verified) and not errors and not pending and all(state["verified"] for state in lanes.values()),
            "verifiedLanes": len(verified), "pendingRequests": len(pending), "errors": errors[:8]}

def inspect(lines, surface, window, generation=None):
    chosen = False
    faults = []
    fault_count = 0
    stable = []
    stable_count = 0
    pages = []
    active = generation is None
    found = False
    ended = False
    for line in lines:
        if '[TRACE] wgpu-shell session example ' in line:
            try:
                chosen |= json.loads(line.split('[TRACE] wgpu-shell session example ', 1)[1])['exampleId'] == 'house'
            except (ValueError, KeyError):
                pass
        if generation is not None:
            ingress = re.search(r'\[TRACE\] ui-doc ingress window=(\S+) generation=(\d+)(?:\s|$)', line)
            if ingress and ingress[1] == window:
                if found and int(ingress[2]) != generation:
                    active, ended = False, True
                elif not ended and int(ingress[2]) == generation:
                    active, found = True, True
            if not active:
                continue
        if "[TRACE] ui-scene-resource " in line:
            try:
                event = json.loads(line.split("[TRACE] ui-scene-resource ", 1)[1])
                pages.append(event if isinstance(event, dict) else {"window": window, "generation": generation, "event": "invalid"})
            except ValueError:
                pages.append({"window": window, "generation": generation, "event": "invalid"})
        if re.search(r'ui-doc (?:resource|reconcile|page) fault|original-turn\..*(?:refused|invariant)|\bpanicked at\b', line, re.I):
            fault_count += 1
            if len(faults) < 8:
                faults.append(line[:1000])
        if '[TRACE] world3d surface=' not in line:
            continue
        match = re.search(r'world3d surface=(\S+).*?draws=(\d+).*?instances=(\d+).*?passes=(\d+).*?state-draws=(\d+).*?state-instances=(\d+).*?bridge=(\S+).*?apply=(\S+).*?apply-faulted=(\S+).*?rebuild=(\S+).*?fault=(\S+).*?meshes=\[(.*?)\].*?meshes=(\d+)b instances=(\d+)b.*?lanes=\[([^]]*)\]', line)
        if not match or match[1] != surface:
            continue
        _, draws, instances, passes, state_draws, state_instances, bridge, apply, apply_faulted, rebuild, fault, mesh_rows, mesh_bytes, instance_bytes, lane_rows = match.groups()
        lanes = dict(re.findall(r'(?:^|,)([^:,]+):(\d+)', lane_rows))
        mesh_valid = any(int(v) > 0 and int(i) > 0 for v, i in re.findall(r':v(\d+)/i(\d+)', mesh_rows))
        settled = all(value == 'false' for value in (bridge, apply, apply_faulted, rebuild)) and fault == 'None'
        extents = lanes.get('meshes') == mesh_bytes and lanes.get('instances') == instance_bytes and int(mesh_bytes) > 2 and int(instance_bytes) > 2
        if settled and extents and mesh_valid and all(int(value) > 0 for value in (draws, instances, passes, state_draws, state_instances)):
            stable.append({'surface': surface, 'draws': int(draws), 'instances': int(instances), 'meshBytes': int(mesh_bytes), 'instanceBytes': int(instance_bytes)})
            stable = stable[-2:]
            stable_count += 1
        else:
            stable.clear()
            stable_count = 0
    page_result = inspect_pages(pages, window, generation)
    return {'houseSelected': chosen, 'faultCount': fault_count, 'faults': faults, 'qualifiedCensusCount': stable_count, 'lastCensus': stable[-1] if stable else None,
            'censusPass': chosen and not fault_count and len(stable) >= 2 and stable[-1] == stable[-2],
            **page_result,
            'nativeEndToEndPass': False,
            'remaining': ['confirm the actual on-screen Family House visually', 'verify executable and model publication receipts and source freshness', 'close and reopen the same window and verify retirement']}

def bounded_log_lines(source, start, end=None):
    """📏️ Reads an immutable byte interval of complete trace lines from a growing log."""
    size = os.fstat(source.fileno()).st_size
    stop = size if end is None else end
    if not 0 <= start <= stop <= size:
        raise ValueError('outside diagnostic log')
    if stop - start > 64 * 1024 * 1024:
        raise ValueError('diagnostic interval exceeds 64 MiB')
    for boundary in (start, end):
        if boundary:
            source.seek(boundary - 1)
            if source.read(1) != b'\n':
                raise ValueError('diagnostic interval must end and start at line boundaries')
    source.seek(start)
    while source.tell() < stop:
        line = source.readline(stop - source.tell())
        if not line:
            raise ValueError('diagnostic log was truncated while reading')
        yield line.decode('utf-8', errors='replace')

def main():
    parser = argparse.ArgumentParser(description='Check native diagnostic census and page drain; never certifies end-to-end rendering.')
    parser.add_argument('log', type=Path)
    parser.add_argument('--surface', required=True, help='Exact surface id observed in the native run')
    parser.add_argument('--window', required=True, help='Exact runtime window id in resource events')
    parser.add_argument('--generation', type=int, help='Exact observed window generation; restrict evidence to its ingress interval')
    parser.add_argument('--start-byte', type=int, default=0, help='First byte of a complete trace line, inclusive')
    parser.add_argument('--end-byte', type=int, help='Boundary after a complete trace line, exclusive')
    args = parser.parse_args()
    try:
        with args.log.open('rb') as source:
            result = inspect(bounded_log_lines(source, args.start_byte, args.end_byte), args.surface, args.window, args.generation)
    except (OSError, ValueError) as error:
        parser.error(str(error))
    print(json.dumps(result, indent=2))
    return 0 if result['censusPass'] and result['pageDrainPass'] else 1

if __name__ == '__main__':
    sys.exit(main())
