"""🧮️ Run the retained TypeScript reader against the neutral run-many vectors."""

import argparse
import hashlib
import json
import shutil
import subprocess
import tempfile
from pathlib import Path


HARNESS = '''
import {readRunManyRequestV1} from "./🧭️selection/🏃️run-many/🟦️.ts";
const fixture=await Bun.file(new URL("./cases.json",import.meta.url)).json();
let checked=0;
for(const row of fixture.accepted) {
 const actual=readRunManyRequestV1(["run-many",...row.arguments]);
 const canonical=value=>JSON.stringify(Object.fromEntries(Object.entries(value).sort(([a],[b])=>a.localeCompare(b))));
 if(canonical(actual)!==canonical(row.request))throw Error(JSON.stringify({expected:row.request,actual}));
 checked++;
}
for(const row of fixture.refused) {
 let error;
 try{readRunManyRequestV1(["run-many",...row.arguments]);}catch(fault){error=fault.message;}
 if(error!==row.error)throw Error(JSON.stringify({expected:row.error,error}));
 checked++;
}
console.log(JSON.stringify({checked}));
'''


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bun", type=Path)
    parser.add_argument("build", type=Path)
    parser.add_argument("scratch", type=Path)
    args = parser.parse_args()
    files = [
        "🧭️selection/🏃️run-many/🟦️.ts",
        "🧭️selection/🏃️run-many/🧬️schema/🔣️.json",
        "🧭️selection/📥️options/🟦️.ts",
        "🧭️selection/📥️options/🛂️arguments/🟦️.ts",
        "🧬️schema/🚪️admission.json",
    ]
    with tempfile.TemporaryDirectory(prefix="rm-", dir=args.scratch) as root:
        root = Path(root)
        digest = hashlib.sha256()
        for path in files:
            target = root / path
            target.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(args.build / path, target)
            target_bytes = target.read_bytes()
            assert target_bytes == (args.build / path).read_bytes()
            digest.update(target_bytes)
        shutil.copyfile(args.build / "🧭️selection/🏃️run-many/🧪️tests/🔣️.json", root / "cases.json")
        (root / "main.ts").write_text(HARNESS, encoding="utf-8")
        result = subprocess.run([args.bun, "run", "--no-install", "main.ts"], cwd=root, capture_output=True, timeout=15, check=True)
        print(json.dumps({**json.loads(result.stdout), "sourceDigest": digest.hexdigest()}))


if __name__ == "__main__":
    main()
