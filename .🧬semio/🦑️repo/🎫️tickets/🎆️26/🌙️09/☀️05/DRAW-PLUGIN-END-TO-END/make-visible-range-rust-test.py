#!/usr/bin/env python3
import json
from pathlib import Path
root = Path(__file__).parent
fixture = json.loads((root / 'visible-tree-range-fixture.json').read_text())
source = (root / 'visible-tree-range-prototype.rs').resolve()
out = root / '🗑️generated' / 'visible-range-rust'
out.mkdir(parents=True, exist_ok=True)
q = lambda value: json.dumps(value, ensure_ascii=False)
lines = [f'#[path = {q(str(source))}] mod model;', 'use model::{Row, Version, VisibleRange, Status, Refusal};', 'const V: Version = Version { revision: 1, expansion: 1 };']
for number, case in enumerate(fixture['cases']):
    paths = {row['path']: index for index, row in enumerate(fixture['rows'])}
    lines += [f'#[test] fn fixture_{number}() {{', 'let rows = [']
    for row in fixture['rows']:
        parent = 'None' if row['parent'] is None else f'Some({paths[row["parent"]]})'
        target = 'None' if row['target'] is None else f'Some({q(row["target"])})'
        opened = case['open'].get(row['path'], row.get('defaultOpen', False))
        lines.append(f'Row {{ parent: {parent}, ordinal: {row["order"]}, open: {str(opened).lower()}, target: {target} }},')
    lines.append('];')
    for step in case['steps']:
        anchor, target = paths[case['anchor']], paths[step['target']]
        if step.get('expectedRefusal'):
            lines += [f'let mut job=VisibleRange::new(&rows,V,{anchor},{target},20,100);', 'assert_eq!(job.advance(100,100,Version { revision: 2, expansion: 1 },false),Status::Stale);']
        else:
            expected=', '.join(q(value) for value in step['expectedSelected'])
            lines += ['for work in [1,2,7,100] {',f'let mut job=VisibleRange::new(&rows,V,{anchor},{target},20,100);', 'assert_eq!(job.advance(0,0,V,false),Status::Pending);', 'let mut grant=0; let mut turns=0; loop { turns+=1; assert!(turns < 100); grant+=1; match job.advance(work,grant,V,false) { Status::Pending=>{}, Status::Ready=>break, other=>panic!("{other:?}") } }',f'assert_eq!(job.finish(V,false).unwrap(),vec![{expected}]);', '}']
    lines.append('}')
lines += ['#[test] fn revocation_and_limits() {', 'let rows=[Row{parent:None,ordinal:0,open:true,target:Some("a")},Row{parent:None,ordinal:1,open:false,target:Some("b")}];', 'let mut limited=VisibleRange::new(&rows,V,0,1,2,1); assert_eq!(limited.advance(5,5,V,false),Status::Refused(Refusal::SelectionLimit));', 'let mut wait=VisibleRange::new(&rows,V,0,1,2,2); assert_eq!(wait.advance(5,0,V,false),Status::Pending); assert_eq!(wait.advance(5,2,V,false),Status::Ready); assert_eq!(wait.finish(Version{revision:1,expansion:2},false),Err(Status::Stale));', 'let mut cancelled=VisibleRange::new(&rows,V,0,1,2,2); assert_eq!(cancelled.advance(1,2,V,false),Status::Pending); assert_eq!(cancelled.advance(1,2,V,true),Status::Cancelled); assert_eq!(cancelled.finish(V,false),Err(Status::Cancelled));', 'let mut missing=VisibleRange::new(&rows,V,0,99,2,2); assert_eq!(missing.advance(5,2,V,false),Status::Refused(Refusal::MissingEndpoint));', 'let mut single=VisibleRange::new(&rows,V,1,1,2,2); assert_eq!(single.advance(5,2,V,false),Status::Ready); assert_eq!(single.finish(V,false).unwrap(),vec!["b"]);', 'let deep=[Row{parent:None,ordinal:0,open:true,target:Some("a")},Row{parent:Some(0),ordinal:0,open:true,target:Some("b")},Row{parent:Some(1),ordinal:0,open:true,target:Some("c")},Row{parent:None,ordinal:1,open:false,target:Some("d")}];', 'let mut metered=VisibleRange::new(&deep,V,0,3,4,4); assert_eq!(metered.advance(3,4,V,false),Status::Pending); for _ in 0..3 { assert_eq!(metered.advance(1,4,V,false),Status::Pending); } assert_eq!(metered.advance(1,4,V,false),Status::Ready); assert_eq!(metered.finish(V,false).unwrap(),vec!["a","b","c","d"]);', '}']
(out / 'test.rs').write_text('\n'.join(lines) + '\n')
print(out / 'test.rs')
