"""🧪 Exercise the exact staged Find change against a Python casefold oracle."""
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
ticket = Path(__file__).parent
owner = root / '🧰️framework/🔨️modules/◻️2d/📝️text/🔤️font/🧵️shape/🌐️unicode/🔠️case-fold'
search = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/🔍️search/🦀️.rs'
gen = ticket / '🗑️generated'
gen.mkdir(exist_ok=True)
result = subprocess.run([sys.executable, str(ticket / 'pdf-full-casefold-oracle.py'), str(owner / '🔣️.bin')], check=True, capture_output=True, text=True, encoding='utf-8', env={**os.environ, 'PYTHONUTF8': '1'})
expected = json.loads(result.stdout)
source = search.read_text(encoding='utf-8')
start = source.index('/// 📝 One searchable text run')
end = source.index('/// ⏭️ The hit after')
actual = source[start:end]
before = '    let lower = (!match_case).then(|| character.to_lowercase());\n    exact.into_iter().chain(lower.into_iter().flatten())'
after = '    let folded = (!match_case).then(|| semio_framework_unicode_case_fold::case_fold(character));\n    exact.into_iter().chain(folded.into_iter().flatten())'
assert actual.count(before) == 1
proposed = actual.replace(before, after)
lit = lambda value: json.dumps(value, ensure_ascii=False)
rows = []
for case in expected['cases']:
    hits = '&[' + ','.join('(' + ','.join(map(str, hit)) + ')' for hit in case['hits']) + ']'
    one = '&[' + ','.join(map(lit, case['one'])) + ']'
    all_result = 'None' if case['all'] is None else 'Some(' + lit(case['all']) + ')'
    values = [lit(case['name']), lit(case['text']), lit(case['query']), str(case['matchCase']).lower(), lit(case['replacement']), hits, one, all_result]
    rows.append('check(' + ','.join(values) + ');')
code = r'''
#![allow(dead_code)]
#[path = OWNER] mod fold;
mod prior { PRIOR }
mod candidate { use crate::fold as semio_framework_unicode_case_fold; PROPOSED }
use candidate::{page_hits, FindPattern};
fn replace_run(text: &str, query: &str, replacement: &str, match_case: bool, offset: Option<usize>) -> Option<String> { FindPattern::new(query, match_case)?.replaced_text(text, replacement, offset, usize::MAX).unwrap() }
PRODUCT_TEST
fn check(name: &str, text: &str, query: &str, sensitive: bool, replacement: &str, expected: &[(usize,usize,usize)], one: &[&str], all: Option<&str>) {
    let mut pattern = match candidate::FindPattern::new(query, sensitive) {
        Some(pattern) => pattern,
        None => { assert!(query.is_empty() && expected.is_empty(), "{name}"); return; }
    };
    let mut hits = Vec::new();
    pattern.extend_page_hits(3, [("run", text)], &mut hits);
    let got: Vec<_> = hits.iter().map(|hit| { let range=pattern.range_at(text,hit.offset).unwrap(); (hit.offset,range.start,range.end) }).collect();
    assert_eq!(got, expected, "spans: {name}");
    assert_eq!(pattern.count(text), expected.len(), "count: {name}");
    assert_eq!(pattern.first_offset(text), expected.first().map(|x| x.0), "first: {name}");
    assert_eq!(pattern.replaced_text(text,replacement,None,usize::MAX).unwrap().as_deref(), all, "replace all: {name}");
    if let Some(value) = all {
        assert_eq!(pattern.replaced_text(text,replacement,None,value.len()).unwrap().as_deref(),Some(value),"exact all cap: {name}");
        if !value.is_empty() {assert_eq!(pattern.replaced_text(text,replacement,None,value.len()-1),Err(candidate::FindReplacementRefusal::Capacity),"short all cap: {name}");}
    } else {assert!(pattern.replaced_text(text,replacement,None,0).unwrap().is_none());}
    for ((offset,_,_), value) in expected.iter().zip(one) {
        assert_eq!(pattern.replaced_text(text,replacement,Some(*offset),value.len()).unwrap().as_deref(), Some(*value), "replace one: {name}");
        if !value.is_empty() {assert_eq!(pattern.replaced_text(text,replacement,Some(*offset),value.len()-1),Err(candidate::FindReplacementRefusal::Capacity),"short one cap: {name}");}
    }
    assert!(pattern.replaced_text(text,replacement,Some(usize::MAX),usize::MAX).unwrap().is_none(), "invalid selection: {name}");
    let mut resumed = Vec::new();
    let mut cursor = candidate::FindRunCursor::default();
    loop { let mut budget=1; if pattern.extend_run_hits(3,"run",text,&mut cursor,&mut budget,&mut resumed) { break; } }
    assert_eq!(resumed, hits, "resumption: {name}");
}
fn main() {
    let mut count=0;
    for line in include_str!(CORPUS).lines() {
        let body=line.split('#').next().unwrap().trim();
        if body.is_empty() { continue; }
        let fields: Vec<_>=body.split(';').map(str::trim).collect();
        if fields[1] != "C" && fields[1] != "F" { continue; }
        let scalar=char::from_u32(u32::from_str_radix(fields[0],16).unwrap()).unwrap();
        let expected: String=fields[2].split_whitespace().map(|part| char::from_u32(u32::from_str_radix(part,16).unwrap()).unwrap()).collect();
        assert_eq!(fold::case_fold(scalar).collect::<String>(), expected, "U+{:04X}", scalar as u32);
        count+=1;
    }
    assert_eq!(count,1557);
    assert_eq!(prior::FindPattern::new("ss",false).unwrap().count("ß"),0);
    assert_eq!(candidate::FindPattern::new("ss",false).unwrap().count("ß"),1);
    assert_eq!(prior::FindPattern::new("σ",false).unwrap().count("ς"),0);
    assert_eq!(candidate::FindPattern::new("σ",false).unwrap().count("ς"),1);
    assert_eq!(prior::FindPattern::new("ffi",false).unwrap().count("ﬃ"),0);
    assert_eq!(candidate::FindPattern::new("ffi",false).unwrap().count("ﬃ"),1);
    ROWS
    find_and_replace_default_full_case_fold();
    println!("1,557 Unicode 16 records and portable Find/Replace cases passed; three prior-to-candidate transitions verified");
}
'''
code = code.replace('OWNER', lit(str(owner / '🦀️.rs'))).replace('PRIOR', actual).replace('PROPOSED', proposed).replace('CORPUS', lit(str(ticket / 'unicode-word-16/CaseFolding.txt'))).replace('ROWS', '\n'.join(rows)).replace('PRODUCT_TEST', (ticket / 'pdf-full-casefold-product-test.rs').read_text(encoding='utf-8').replace('#[test]\n', ''))
src = gen / 'pdf-full-casefold-bounded-extracted.rs'
bin = gen / ('pdf-full-casefold-bounded-check.exe' if sys.platform == 'win32' else 'pdf-full-casefold-bounded-check')
try:
    src.write_text(code, encoding='utf-8')
    subprocess.run(['rustup.exe' if sys.platform == 'win32' else 'rustup', 'run', 'nightly-2026-07-20', 'rustc', '--edition=2021', str(src), '-o', str(bin)], check=True)
    subprocess.run([str(bin)], check=True)
    print(f"{len(expected['cases'])} portable cases; {expected['priorSliceCases']} existing cursor vectors preserve lowercase expectations; Python Unicode {expected['pythonUnicode']}")
finally:
    src.unlink(missing_ok=True)
    bin.unlink(missing_ok=True)
