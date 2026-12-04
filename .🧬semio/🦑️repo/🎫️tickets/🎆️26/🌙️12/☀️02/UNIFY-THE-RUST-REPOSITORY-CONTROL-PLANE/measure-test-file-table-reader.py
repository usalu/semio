"""Compare bounded and general document readers on every live test suite table."""
from pathlib import Path
import json
import subprocess
import sys

ticket = Path(__file__).resolve().parent
repo = Path.cwd()
out = ticket / "🗑️generated"
source = out / "table-reader-comparison.rs"
source.write_text("""
use semio_framework_schema_validator::{OwnedJsonSchemaValidator, parse_bounded_buffer, JsonBufferBounds};
use std::time::Instant;

fn main() {
    let mut args = std::env::args_os().skip(1);
    let schema = std::fs::read_to_string(args.next().unwrap()).unwrap();
    let validator = OwnedJsonSchemaValidator::compile(&schema).unwrap();
    let texts: Vec<_> = args.map(|path| std::fs::read_to_string(path).unwrap()).collect();
    let read = |text: &str, bounded| {
        if bounded {
            let value = parse_bounded_buffer(text, JsonBufferBounds { maximum_bytes: 262144, maximum_depth:u32::MAX, maximum_entries:262144 }, &||false).unwrap();
            let progress = validator.validate_value_observing(&value, &Default::default(), &||false).unwrap();
            (value, progress)
        } else {
            validator.validate_document_observing(text, &Default::default(), &||false).unwrap()
        }
    };
    for text in &texts {
        let baseline = read(text, false);
        let buffered = read(text, true);
        assert_eq!(baseline.0, buffered.0);
        assert_eq!(baseline.1, buffered.1);
    }
    for i in 0..20 {
        for bounded in [i % 2 == 0, i % 2 != 0] {
            let start=Instant::now();
            for text in &texts { std::hint::black_box(read(text, bounded)); }
            println!("{} {}", bounded, start.elapsed().as_nanos());
        }
    }
}
""")
dirs=set()
lib=None
for line in Path(sys.argv[2]).read_text().splitlines():
    if not line.startswith('{"reason":"compiler-artifact"'):continue
    a=json.loads(line)
    for filename in a["filenames"]:
        p=Path(filename)
        if p.suffix in (".rlib",".rmeta",".dylib",".dll",".so"):dirs.add(p.parent)
        if p.suffix==".rlib" and a["target"]["name"]=="semio_framework_schema_validator" and a["profile"]["opt_level"]=="3":lib=p
binary=out/"table-reader-comparison"
subprocess.run([sys.argv[1],"--edition=2021","-C","opt-level=3","-C","lto=thin",*[v for d in sorted(dirs) for v in ("-L","dependency="+str(d))],*[v for p in (lib,lib.with_suffix(".rmeta")) for v in ("--extern","semio_framework_schema_validator="+str(p))],source,"-o",binary],check=True)
schema=next((repo/"🧰️framework/🔨️modules/🏃️process").glob("🧪️testing/🗂️suites/🧬️schema/🔣️.json"))
table=json.loads(schema.read_bytes());table["$ref"]="#/definitions/Table"; selected=out/"table-reader-schema.json";selected.write_text(json.dumps(table,ensure_ascii=False))
policy=next((repo/"🧰️framework/🛍️products/🦑️repo").glob("**/🏗️build/🔬️test-file/🔣️.json"))
tables=[r["table"] for r in json.loads(policy.read_bytes())["tables"]]
from statistics import median
values={"false":[],"true":[]}
for row in subprocess.check_output([binary,selected,*tables],text=True).splitlines():
    name,time=row.split()
    values[name].append(int(time))
print(json.dumps({key:median(rows)/1e6 for key,rows in values.items()}))
