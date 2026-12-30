"""🏷️ Replaces the TypeScript sentences in a recorded case file by the fault codes of the converted profile crate: python3 -I fault-codes.py <case file>."""
import json, pathlib, re, sys

CODES = {
    "Registered actual Cargo profile workspace owner required": "build.profile.owner-unregistered",
    "Closed Cargo profile policy inputs required": "build.profile.inputs-invalid",
    "invalid process.build.exact-finite-cargo-profile-selector-data-required {}": "build.profile.selectors-invalid",
    "Cargo profile bytes per argument # exceed the bound #. / Cargo-Profil-Bytes je Argument # überschreiten die Grenze #.": "build.profile.argument-too-long",
    "Cargo profile selectors # exceed the bound #. / Cargo-Profil-Selektoren # überschreiten die Grenze #.": "build.profile.too-many-selectors",
    "Cargo profile declared arguments # exceed the bound #. / Cargo-Profil-deklarierte Argumente # überschreiten die Grenze #.": "build.profile.too-many-arguments",
    "Build mode must be prototype or release": "build.profile.mode-unknown",
    "Exact compiler writer configuration required": "build.profile.writer-conflict",
    "Actual compiler configuration selector required": "build.profile.selector-missing",
    "Compiler configuration must be an absolute path": "build.profile.configuration-relative",
    "Compiler build storage must be an absolute path": "build.profile.build-directory-relative",
    "Cargo profile requires a value": "build.profile.value-missing",
    "Cargo build declares multiple profiles": "build.profile.multiple-profiles",
    "Cargo profile conflicts with selected build mode": "build.profile.profile-conflict"
}

path = pathlib.Path(sys.argv[1])
cases = json.loads(path.read_text())
for rows in cases.values():
    for row in rows if isinstance(rows, list) else []:
        if "error" in row["result"]:
            row["result"]["error"] = CODES[re.sub(r"\d+", "#", row["result"]["error"])]
path.write_text(json.dumps(cases, ensure_ascii=False, indent=1) + "\n")
