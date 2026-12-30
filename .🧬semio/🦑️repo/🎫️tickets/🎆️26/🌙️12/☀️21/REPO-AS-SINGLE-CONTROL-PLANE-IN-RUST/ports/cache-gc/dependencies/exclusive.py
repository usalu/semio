"""📏️ Reads the physical extents of every file of the dependency store and reports per generation how many bytes no other owner shares. Reads only; macOS."""
import ctypes, ctypes.util, fcntl, json, os, stat, struct, sys

F_LOG2PHYS_EXT = 65

def extents(path, size):
    try:
        handle = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    except OSError:
        return None
    found, at = [], 0
    try:
        while at < size:
            reply = fcntl.fcntl(handle, F_LOG2PHYS_EXT, struct.pack("=IQQ", 0, size - at, at))
            _, length, start = struct.unpack("=IQQ", reply)
            if length <= 0:
                break
            if start < 1 << 62:
                found.append((start, start + ((length + 4095) & ~4095)))
            at += length
    except OSError:
        pass
    finally:
        os.close(handle)
    return found

def union(rows):
    rows.sort()
    out = []
    for start, end in rows:
        if out and start <= out[-1][1]:
            if end > out[-1][1]:
                out[-1][1] = end
        else:
            out.append([start, end])
    return out

def main(store, removable):
    owners = {}
    for name in sorted(os.listdir(os.path.join(store, "j"))):
        owners["j/" + name] = os.path.join(store, "j", name)
    for name in sorted(os.listdir(store)):
        if name != "j" and os.path.isdir(os.path.join(store, name)):
            owners[name] = os.path.join(store, name)
    facts, blocks = {}, {}
    for owner, root in owners.items():
        rows, apparent, files, unread = [], 0, 0, 0
        for directory, _, names in os.walk(root):
            for name in names:
                path = os.path.join(directory, name)
                info = os.lstat(path)
                if not stat.S_ISREG(info.st_mode):
                    continue
                files += 1
                apparent += info.st_blocks * 512
                found = extents(path, info.st_size)
                if found is None:
                    unread += 1
                else:
                    rows.extend(found)
        blocks[owner] = union(rows)
        facts[owner] = {"files": files, "allocated": apparent, "unread": unread, "referenced": sum(e - s for s, e in blocks[owner])}
        print(owner, facts[owner], file=sys.stderr, flush=True)
    events = []
    for owner, spans in blocks.items():
        for start, end in spans:
            events.append((start, 1, owner))
            events.append((end, 0, owner))
    events.sort(key=lambda event: (event[0], event[1]))
    exclusive, active, previous, freed, total = dict.fromkeys(owners, 0), set(), 0, 0, 0
    group = {"j/" + key for key in removable}
    for at, opening, owner in events:
        if active and at > previous:
            total += at - previous
            if len(active) == 1:
                exclusive[next(iter(active))] += at - previous
            if active <= group:
                freed += at - previous
        previous = at
        active.add(owner) if opening else active.discard(owner)
    for owner in owners:
        facts[owner]["exclusive"] = exclusive[owner]
    print(json.dumps({"owners": facts, "removable": sorted(removable), "freedByRemovable": freed, "unionOfAll": total}))

main(sys.argv[1], sys.argv[2:])
