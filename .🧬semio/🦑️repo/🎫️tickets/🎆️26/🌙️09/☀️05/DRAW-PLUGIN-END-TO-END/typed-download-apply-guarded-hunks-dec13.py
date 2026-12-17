"""🧷 Apply byte-exact unified hunks without altering surrounding files."""
import re

def read_patch(patch):
    result = {}
    current = None
    hunk = None
    for line in patch.splitlines(keepends=True):
        if line.startswith("--- a/"):
            current = line[6:].strip()
            assert current not in result
            result[current] = []
        elif line == "--- /dev/null\n":
            current = None
        elif line.startswith("+++ b/"):
            path = line[6:].strip()
            if current is None:
                current = path
                assert current not in result
                result[current] = []
            assert current == path
        elif line.startswith("@@"):
            match = re.match(r"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", line)
            assert match, line
            old_start, old_length, new_start, new_length = (int(value) if value is not None else 1 for value in match.groups())
            hunk = (old_start, old_length, new_start, new_length, [], [])
            result[current].append(hunk)
        else:
            assert hunk is not None and line[0] in " +-", line
            if line[0] != "+":
                hunk[4].append(line[1:])
            if line[0] != "-":
                hunk[5].append(line[1:])
    return result

def apply_hunks(source, hunks):
    lines = source.decode().splitlines(keepends=True)
    output = []
    position = 0
    for old_start, old_length, new_start, new_length, before, after in hunks:
        start = old_start - 1 if old_length else old_start
        target = new_start - 1 if new_length else new_start
        assert position <= start and len(before) == old_length and len(after) == new_length
        assert lines[start:start + old_length] == before, (start, [(i,repr(a),repr(b)) for i,(a,b) in enumerate(zip(lines[start:start + old_length],before)) if a!=b][:3])
        output.extend(lines[position:start])
        assert len(output) == target
        output.extend(after)
        position = start + old_length
    output.extend(lines[position:])
    return "".join(output).encode()

