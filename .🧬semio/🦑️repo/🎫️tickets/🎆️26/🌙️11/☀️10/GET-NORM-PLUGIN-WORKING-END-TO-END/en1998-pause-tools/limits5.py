"""The two retrofit capacities of the build pause join the range of the entered numbers: limits5.py <✳️any folder>."""
import json,pathlib,sys
S=pathlib.Path(sys.argv[1])/'🧬️schema'
p=S/'🕳️inputs/🎚️model-range/🦀️.rs'; t=p.read_text(encoding='utf8'); a='gamma_el chord_rotation_yield_rad chord_rotation_ultimate_rad '
assert t.count(a)==1
p.write_text(t.replace(a,a+'retrofit_chord_rotation_yield_rad retrofit_chord_rotation_ultimate_rad '),encoding='utf8')
p=S/'🧪️tests/🧫️fixtures/🎚️number-ranges/🔣️.json'; d=json.loads(p.read_text(encoding='utf8')); f=d['En1998Assessment']['notNegative']
assert 'retrofitChordRotationYieldRad' not in f
f[:]=sorted(f+['retrofitChordRotationYieldRad','retrofitChordRotationUltimateRad'])
p.write_text(json.dumps(d,indent=2,ensure_ascii=False)+'\n',encoding='utf8')
