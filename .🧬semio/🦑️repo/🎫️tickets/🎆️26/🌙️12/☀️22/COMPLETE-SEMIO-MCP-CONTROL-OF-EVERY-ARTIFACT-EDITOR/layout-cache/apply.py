#!/usr/bin/env python3
"""🗺️ A record layout is built once per thread and producer instead of once per record printed or read on the uncontrolled
paths: python3 apply.py [--root <tree>] [--check] (safe to run twice). Controlled paths keep building under their budgets."""
import os, re, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
M = '🧰️framework/🔨️modules/'
PRODUCER = M + '🗣️dsl/🧬️schema/🏭️producer/🦀️.rs'
SITES = [M + '🗣️dsl/🧬️schema/' + name + '/🦀️.rs' for name in ('🖨️printing', '🗺️shape-parsing', '📒️records-and-tables')] + [M + '🎒️pack/🌱️value/🧮️table-soa/🦀️.rs', M + '🎒️pack/🌱️value/📝️record-encode/🦀️.rs']
ANCHOR = 'impl RecordSpecProducer{\n'
SHARED = '''impl RecordSpecProducer{
    /// 📦️ The layout of this producer, built once per thread and then shared: printing and reading a table or a list of
    /// records asked for it once per record, each time as a new allocation tree.
    pub fn shared(&self)->std::rc::Rc<RecordSpec>{
        thread_local!{static BUILT:std::cell::RefCell<std::collections::HashMap<usize,std::rc::Rc<RecordSpec>>>=Default::default();}
        let key=self.ordinary as usize;
        if let Some(spec)=BUILT.with_borrow(|built|built.get(&key).cloned()){return spec}
        let spec=std::rc::Rc::new((self.ordinary)());
        BUILT.with_borrow_mut(|built|built.entry(key).or_insert(spec).clone())
    }
'''
writes, problems = {}, []
text = open(PRODUCER, encoding='utf-8').read()
if 'pub fn shared(&self)' not in text:
    if text.count(ANCHOR) == 1:
        writes[PRODUCER] = text.replace(ANCHOR, SHARED)
    else:
        problems.append(f'{PRODUCER}: {text.count(ANCHOR)} anchors')
for path in SITES:
    text = open(path, encoding='utf-8').read()
    new = re.sub(r'\((spec_fn|make)\.ordinary\)\(\)', r'\1.shared()', text)
    if path.endswith('record-encode/🦀️.rs'):
        new = new.replace('.map(|(_, f)| (f.ordinary)());', '.map(|(_, f)| f.shared());').replace('encode_record_fields(ctx, spec.as_ref(), record, depth + 1)', 'encode_record_fields(ctx, spec.as_deref(), record, depth + 1)')
    if new != text:
        writes[path] = new
if problems:
    sys.exit('nothing written:\n' + '\n'.join(problems))
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes else None)
for path, value in writes.items():
    open(path, 'w', encoding='utf-8').write(value)
    print('wrote', path)
print(len(writes), 'files written')
