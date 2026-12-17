from hashlib import sha256
from pathlib import Path
import os
import sys
import tempfile

def apply(path, expected, transform):
    before = path.read_bytes()
    assert sha256(before).hexdigest() == expected, str(path)
    after = transform(before.decode()).encode()
    assert after != before
    scratch = Path(__file__).parent / "🗑️generated"
    scratch.mkdir(exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=scratch, delete=False) as out:
        out.write(after)
        temp=Path(out.name)
    try:
        temp.chmod(path.stat().st_mode & 0o777)
        assert path.read_bytes() == before
        os.replace(temp,path)
    finally:
        temp.unlink(missing_ok=True)
    assert path.read_bytes() == after
    print(path, sha256(after).hexdigest())

def replace(text, old, new, count=1):
    assert text.count(old)==count, old
    return text.replace(old,new)

def test(text):
    test="test(\"DIN18599 artifact and snapshot readers preserve the complete shared document\",()=>{\n const ajv=new Ajv({strict:false});\n const doc={...fixture,zones:[{...fixture.zones[0],occupancyProfile:\"lectureHallAuditorium2018\",fanSchedule:\"groupOffice2018\"}],elements:[{...fixture.elements[0],transparentAreaRatio:0.25}],renewables:{...fixture.renewables,pvMonthly:pvMonthlyFixture}};\n expect(ajv.validate(artifactSchema,doc)).toBe(true);\n expect(parseDin18599Artifact(doc)).toEqual(doc);\n expect(parseDin18599Artifact(doc)).toEqual(snapshot.parseDin18599Snapshot(doc));\n for(const invalid of [{...doc,zones:[{...doc.zones[0],occupancyProfile:\"unknown\"}]},{...doc,zones:[{...doc.zones[0],fanSchedule:\"unknown\"}]},{...doc,elements:[{...doc.elements[0],transparentAreaRatio:1.5}]}]){\n  expect(ajv.validate(artifactSchema,invalid)).toBe(false);\n  expect(()=>parseDin18599Artifact(invalid)).toThrow();\n }\n});\n"
    text=replace(text,'import schema from "../../../../🧬️schema/📸️snapshot/🔣️.json";','import schema from "../../../../🧬️schema/📸️snapshot/🔣️.json";\nimport artifactSchema from "../../../../🧬️schema/🔣️.json";\nimport { parseDin18599Artifact } from "../../../../🧬️schema/🟦️.ts";')
    return replace(text,'function ownedFixture():Din18599SqliteSnapshot{',test+'\nfunction ownedFixture():Din18599SqliteSnapshot{')

if sys.argv[1]=="test":
    apply(Path(sys.argv[2]),"4a87e65c6bfbe3338048f1846842f14d6d90acec058d0e9e884a1fa9e5061a02",test)

def reader(text):
    text=replace(text,'from "@semio-tech/norm-js/registry/contract";','from "@semio-tech/norm-js/registry/contract";\nimport { parseFanOperatingSchedule, parsePvMonthlyEvidence, type FanOperatingSchedule, type PvMonthlyEvidence } from "./📸️snapshot/🟦️.ts";')
    text=replace(text,'cWirkWhM2k: number;', 'cWirkWhM2k: number; fanSchedule: FanOperatingSchedule | null;',2)
    text=replace(text,'fc: number; adjacency: string;', 'fc: number; transparentAreaRatio: number | null; adjacency: string;',2)
    text=replace(text,'solarThermalKwhA: number;', 'solarThermalKwhA: number; pvMonthly: PvMonthlyEvidence | null;',2)
    text=replace(text,'cWirkWhM2k: normWireDefault(normWireNumber, () => 0)', 'cWirkWhM2k: normWireDefault(normWireNumber, () => 0), fanSchedule: normWireDefault(normWireNullable(parseFanOperatingSchedule), () => null)')
    text=replace(text,'fc: normWireRequired(normWireNumber), adjacency:', 'fc: normWireRequired(normWireNumber), transparentAreaRatio: normWireRequired(normWireNullable(normWireRange(normWireNumber, {"minimum":0,"maximum":1}))), adjacency:')
    return replace(text,'solarThermalKwhA: normWireRequired(normWireNumber)', 'solarThermalKwhA: normWireRequired(normWireNumber), pvMonthly: normWireDefault(normWireNullable(parsePvMonthlyEvidence), () => null)')

if sys.argv[1]=="reader":
    apply(Path(sys.argv[2]),"02959eaeb8ca85bed1d189b09ce147408e26dc3a24c05dd116a7fc393093677f",reader)
