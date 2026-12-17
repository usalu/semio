#!/usr/bin/env python3
import json
import os
import shutil
import subprocess
import sys
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / '✏️s').is_dir())
base = root / '✏️s/🔌️plugins/🀄️wfc'
fixture = json.loads((base / '🧪️tests/🧫️fill-delta/🔣️.json').read_text())
out = ticket / '🗑️generated'
out.mkdir(exist_ok=True)
rustc = os.environ.get('RUSTC') or shutil.which('rustc')
if not rustc:
    raise SystemExit('Set RUSTC to a Rust compiler')

for dim in (2, 3):
    artifact = '🔲️grid2d' if dim == 2 else '🧱️grid3d'
    tool = '🪣fill' if dim == 2 else '🪣️fill'
    src = base / f'🗿️artifacts/{artifact}/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/{tool}/🦀️.rs'
    text = src.read_text()
    name = f'Grid{dim}d'
    if dim == 2:
        body = text[text.index('/// 🧮 The consumer-side fold'):text.index('/// 🗂️ Live folds')]
        head = '''use std::collections::{BTreeMap,VecDeque}; const TRACE_RING:usize=512;
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Grid2dFillCell {x:u32,y:u32,tile_id:Option<String>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Grid2dFillRemoved {x:u32,y:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Grid2dFillTraceEvent {x:u32,y:u32,tile_id:String,discarded:bool}
#[derive(Clone,Debug,Default)] struct Grid2dFillPayload {delta:bool,run:u64,revision:u64,base:u64,decided:u32,removed:Vec<Grid2dFillRemoved>,assignments:Vec<Grid2dFillCell>,contradiction:bool,done:bool,trace:Vec<Grid2dFillTraceEvent>}
impl Grid2dFillPayload {fn decided_count(&self)->usize {if self.delta {self.decided as usize} else {self.assignments.iter().filter(|x|x.tile_id.is_some()).count()}} fn decode(_: &[u8])->Option<Self>{None}}
'''
    else:
        body = text[text.index('/// 📒 The changed cells'):text.index('static FOLDS:')]
        head = '''use std::collections::{BTreeMap,VecDeque}; const TRACE_RING:usize=512;
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Grid3dFillCell {x:u32,y:u32,z:u32,tile_id:Option<String>}
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Grid3dFillCoordinate {x:u32,y:u32,z:u32}
#[derive(Clone,Debug,Default,PartialEq,Eq)] struct Grid3dFillTraceEvent {x:u32,y:u32,z:u32,tile_id:String,discarded:bool}
#[derive(Clone,Debug,Default)] struct Grid3dFillPayload {source_revision:Vec<u8>,delta:bool,run:u64,revision:u64,base:u64,decided:u32,removed:Vec<Grid3dFillCoordinate>,assignments:Vec<Grid3dFillCell>,contradiction:bool,done:bool,trace:Vec<Grid3dFillTraceEvent>}
impl Grid3dFillPayload {fn decided_count(&self)->usize {if self.revision != 0 {self.decided as usize} else {self.assignments.iter().filter(|x|x.tile_id.is_some()).count()}}}
'''
    def coords(c):
        return f'({c["x"]}u32,{c["y"]}u32,{c["z"]}u32)'
    def rows(items):
        return 'vec![' + ','.join('(' + coords(c) + ',' + json.dumps(c['tile']) + '.to_string())' for c in items) + ']'
    lines = ['fn main(){']
    count = 0
    for case in fixture['cases']:
        w, h = case['dims']['width'], case['dims']['height']
        if dim == 2 and case['dims']['depth'] != 1:
            continue
        interval = case['keyframeInterval']
        tiles = 'vec![' + ','.join(json.dumps(t) + '.into()' for t in fixture['tiles']) + ']'
        if dim == 2:
            lines += [f'{{let mut ledger={name}FillLedger::new({w},{tiles},1,{interval});']
        else:
            lines += [f'{{let mut ledger={name}FillLedger::new({w},{h},vec![7;32],1,{interval}); *ledger.tiles_mut()={tiles};']
        lines += [f'let mut fold={name}FillFold::default();']
        for i, t in enumerate(case['ticks']):
            count += 1
            label = json.dumps(case['id'] + ' tick ' + str(i))
            def node(c): return c['x'] + c['y'] * w + c['z'] * w * h
            for flip in t['flips']:
                lines += [f'assert!(ledger.flip({node(flip)},{fixture["tiles"].index(flip["tile"])},{str(flip["discarded"]).lower()}),{label});']
            if 'resync' in t:
                pairs = ','.join(f'({node(c)},{fixture["tiles"].index(c["tile"])})' for c in t['resync'])
                lines += [f'ledger.resync({"vec![" + pairs + "]" if dim == 2 else "BTreeMap::from([" + pairs + "])"});']
            e = t['expect']
            z = '0' if dim == 2 else 'c.z'
            folded = '((k.0,k.1,0),v.clone())' if dim == 2 else '(*k,v.clone())'
            lines += [f'let tick=ledger.next_tick(false,{str(t.get("done",False)).lower()});',
                f'assert_eq!((tick.delta,tick.revision,tick.base,tick.decided_count(),tick.trace.len()),({str(e["kind"] == "delta").lower()},{e["revision"]},{e["base"]},{e["decided"]},{e["traceLen"]}),{label});',
                f'let changed:Vec<_>=tick.assignments.iter().map(|c|((c.x,c.y,{z}),c.tile_id.clone().unwrap())).collect(); assert_eq!(changed,{rows(e["changed"])},{label});',
                f'let removed:Vec<_>=tick.removed.iter().map(|c|(c.x,c.y,{z})).collect(); let expected:Vec<(u32,u32,u32)>=vec![{",".join(coords(c) for c in e["removed"])}]; assert_eq!(removed,expected,{label});',
                f'assert_eq!({str(not t.get("drop",False)).lower()} && fold.apply(&tick),{str(e["admitted"]).lower()},{label});',
                f'let mut cells:Vec<_>=fold.cells.iter().map(|(k,v)|{folded}).collect(); cells.sort_by_key(|(c,_)|(c.2,c.1,c.0)); assert_eq!(cells,{rows(e["folded"])},{label});']
        lines += ['}']
    lines += [f'println!("Grid{dim}d: {count} fixture ticks passed");' + '}']
    exe = out / f'grid{dim}d-fixture-check'
    proc = subprocess.run([rustc, '--edition', '2021', '-Awarnings', '--crate-name', f'grid{dim}d_fixture_check', '-', '-o', str(exe)], input=head + body + '\n'.join(lines), text=True)
    if proc.returncode:
        sys.exit(proc.returncode)
    subprocess.run([str(exe)], check=True)
