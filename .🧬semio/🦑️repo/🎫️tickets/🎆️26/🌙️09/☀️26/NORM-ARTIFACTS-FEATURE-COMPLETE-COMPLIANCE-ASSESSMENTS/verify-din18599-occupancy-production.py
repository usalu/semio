from pathlib import Path
import ctypes, json, sqlite3, subprocess, sys

root = next(p.parent for p in Path(__file__).resolve().parents if p.name == '.🧬semio')
base = root/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any'
source = (base/'🧬️schema/💡️inferences/⚖️checks/🕰️occupancy-profile/🦀️.rs').read_text()
cases = json.loads((Path(__file__).parent/'din18599-occupancy-preview-cases.json').read_text())
out = Path(__file__).parent/'🗑️generated'; out.mkdir(exist_ok=True)
rust = out/'occupancy.rs'
rust.write_text('''#[derive(Clone,Copy)] enum OccupancyProfile { LectureHallAuditorium2018, Canteen2018 }
'''+source[source.index('pub fn occupancy_hours'):]+'''
#[no_mangle] pub extern "C" fn probe(i: u32) -> u64 {
 let p = if i == 9 { OccupancyProfile::LectureHallAuditorium2018 } else { OccupancyProfile::Canteen2018 };
 let (start,end,days,annual) = occupancy_hours(p);
 ((start as u64) << 48) | ((end as u64) << 32) | ((days as u64) << 16) | annual as u64
}
''')
extension = '.dll' if sys.platform == 'win32' else '.dylib' if sys.platform == 'darwin' else '.so'
library = out/('occupancy'+extension)
subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2021','--crate-type=cdylib',str(rust),'-o',str(library)],check=True)
probe = ctypes.CDLL(str(library)).probe
probe.argtypes = [ctypes.c_uint32]; probe.restype = ctypes.c_uint64
db = sqlite3.connect(':memory:')
for case in cases:
    actual = db.execute("select (julianday('2000-01-01 ' || ?) - julianday('2000-01-01 ' || ?)) * 24 * ?", (case['end'], case['start'], case['days'])).fetchone()[0]
    result = probe(case['profile'])
    start, end, days, annual = (result >> 48, (result >> 32) & 65535, (result >> 16) & 65535, result & 65535)
    assert (start,end,days,annual) == (int(case['start'][:2]),int(case['end'][:2]),case['days'],case['hoursPerYear'])
    assert abs(actual-annual) < 1e-6
print(f'{len(cases)} extracted production schedule cases match SQLite')
