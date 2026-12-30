from pathlib import Path
import re
import tomllib

patch = (Path(__file__).parent / "🧩️binary-registration.patch").read_text().splitlines(keepends=True)
i = 0
checked = 0
while i < len(patch):
    assert patch[i].startswith("--- a/") and patch[i + 1].startswith("+++ b/")
    source = patch[i][6:].rstrip("\n")
    assert patch[i + 1][6:].rstrip("\n") == source
    original = Path(source).read_text().splitlines(keepends=True)
    i += 2
    cursor = 0
    result = []
    while i < len(patch) and patch[i].startswith("@@"):
        match = re.match(r"@@ -(\d+)(?:,\d+)? \+\d+(?:,\d+)? @@", patch[i])
        assert match
        start = int(match.group(1)) - 1
        assert cursor <= start
        result.extend(original[cursor:start])
        cursor = start
        i += 1
        while i < len(patch) and not patch[i].startswith(("@@", "--- a/")):
            op, line = patch[i][0], patch[i][1:]
            assert op in " +-"
            if op != "+":
                assert cursor < len(original) and original[cursor] == line, (source, cursor + 1)
                cursor += 1
            if op != "-": result.append(line)
            i += 1
    result.extend(original[cursor:])
    candidate = "".join(result)
    if source.endswith("Cargo.toml"):
        parsed = tomllib.loads(candidate)
        binary = parsed.get("dependencies", {}).get("semio-s-artifact-stdio-binary") or parsed.get("dev-dependencies", {}).get("semio-s-artifact-stdio-binary")
        if binary:
            assert binary["features"] == ["registration"]
        else:
            assert parsed["features"]["registration"] == ["dep:semio-s-artifact-stdio-binary-editor", "dep:semio-s-artifact-stdio-binary-io-registry"]
            for name in ("semio-s-artifact-stdio-binary-editor", "semio-s-artifact-stdio-binary-io-registry"):
                assert parsed["dependencies"][name]["optional"] is True
        checked += 1
        print(source, "TOML valid and feature contract holds")
assert checked == 4
