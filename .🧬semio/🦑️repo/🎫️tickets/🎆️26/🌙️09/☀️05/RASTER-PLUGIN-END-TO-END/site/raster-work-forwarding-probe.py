#!/usr/bin/env python3
"""🧪️ Compile the exact Raster forwarding body against a deref-only caller."""
from pathlib import Path
import argparse, json, os, re, subprocess, sys, tempfile
parser=argparse.ArgumentParser()
parser.add_argument("--source", type=Path)
parser.add_argument("--red", action="store_true")
args=parser.parse_args()
if args.red and args.source is None: parser.error("--red requires an explicit previous adapter --source")
root=next(parent for parent in Path(__file__).resolve().parents if (parent/"🧰️framework").is_dir())
source=args.source or root/'✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/♻️retirement/🦀️.rs'
fixture=root/'✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🔨️modules/🏠️host/🧰️owned/🧪️tests/raster-work-grant.json'
s=source.read_text();body=re.search(r'fn fuel_remaining\(&self\)->u64\{([^{}]+)\}',s[s.index('impl RasterWork for semio_framework_job::StepContext'):]).group(1)
row=json.loads(fixture.read_text());template="""use std::ops::Deref;
struct Ledger(u64); impl Ledger { fn fuel_remaining(&self)->u64 { self.0 } }
mod semio_framework_job { pub struct StepContext(pub(crate) super::Ledger); impl std::ops::Deref for StepContext { type Target=super::Ledger; fn deref(&self)->&Self::Target { &self.0 } } }
trait RasterWork { fn fuel_remaining(&self)->u64; }
impl RasterWork for semio_framework_job::StepContext { fn fuel_remaining(&self)->u64 { BODY } }
#[test] fn grants(){let mut cx=semio_framework_job::StepContext(Ledger(FUEL));cx.0.0-=SPENT;let work:&dyn RasterWork=&cx;assert_eq!(work.fuel_remaining(),REMAINING);cx.0.0-=1;assert_eq!(RasterWork::fuel_remaining(&cx),AFTER);}
"""
for k,v in {'BODY':body,'FUEL':row['fuel'],'SPENT':row['spent'],'REMAINING':row['remaining'],'AFTER':row['afterUnit']}.items():template=template.replace(k,str(v))
out=Path(__file__).resolve().parent.parent/'🗑️generated';out.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=out) as d:
 p=Path(d)/'probe.rs'; binary=Path(d)/('probe.exe' if os.name == 'nt' else 'probe');p.write_text(template)
 build=subprocess.run(['repo','tools','exec','--light','rustc','--','--edition=2021','-D','unconditional_recursion','--test',str(p),'-o',str(binary)],capture_output=True,text=True,timeout=60)
 if args.red:
  assert build.returncode and 'function cannot return without recursing' in build.stderr, build.stdout+build.stderr
  print('RED: exact forwarding fails unconditional_recursion');sys.exit(0)
 if build.returncode:print(build.stdout+build.stderr);sys.exit(build.returncode)
 run=subprocess.run([str(binary)],capture_output=True,text=True,timeout=10);print(run.stdout+run.stderr);sys.exit(run.returncode)
