#!/usr/bin/env python3
"""🌪️ Copies only the burst law from the live tree (cwd) into another tree. Usage: python3 <this file> <tree root>"""
import pathlib,re,sys
root=pathlib.Path(sys.argv[1]);live=pathlib.Path('.')
B='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/';D=B+'🎞️command/📥️custody/🛂️manifest/'
def block(path,start,end):
    s=(live/path).read_text();a=s.index(start);return s[a:s.index(end,a)]
def insert(path,marker,anchor,text):
    f=root/path;s=f.read_text()
    if marker in s:return
    if s.count(anchor)!=1:sys.exit(f"{path}: {s.count(anchor)} matches of {anchor[:80]!r}")
    f.write_text(s.replace(anchor,text+anchor))
tests=D+'metadata-tests.rs';anchor='#[doc(hidden)]\npub fn original_manifest_surface_refresh_law(){'
insert(tests,'survives_a_burst',anchor,block(tests,'thread_local!{static BURST_MICROS',anchor))
mod=D+'🦀️.rs';export='#[doc(hidden)]\n#[cfg(feature="original-actor-context-testing")]\n/// 🌪️ Runs a seeded burst'
f=root/mod;s=f.read_text()
if 'original_manifest_burst_law' not in s:
    a=(live/mod).read_text().index(export);text=(live/mod).read_text()[a:].split('pub fn original_manifest_burst_law',1)[0]
    line=next(l for l in (live/mod).read_text().split('\n') if l.startswith('pub fn original_manifest_burst_law'))
    f.write_text(s.rstrip('\n')+'\n\n'+text+line+'\n')
ops=B+'🧰️ops/🧪️tests/original-view-read.rs';anchor='#[test]\nfn abandoned_archive_response_keeps_its_recovery_lease(){'
insert(ops,'original_manifest_burst_law',anchor,block(ops,'#[test]\nfn original_manifest_metadata_survives_a_burst',anchor))
j=D+'metadata.json';s=(root/j).read_text()
if '"burst"' not in s:
    text=(live/j).read_text();found=re.search(r'"burst": \{.*?\n  \}',text,re.S).group(0)
    (root/j).write_text(s.rstrip()[:-1].rstrip()+',\n  '+found+'\n}\n')
