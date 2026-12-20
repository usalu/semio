"""📦️ Lands the tested engine and ledger batch from the scratch workspace into the live tree: only files whose live bytes are still the base the final run started from, definitions before importers, at most five files close together and 15 s apart; dry run without --write."""
import hashlib, json, os, sys, time
W, M = '/Users/ueli/Documents/semio/', '🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/'
SW = '/private/tmp/claude-501/s/987926394926/scratchpad/sw/' + M
ENGINE = {'🌿️git/📚️committed/🦀️.rs': ('de8243738685', 'ed72ddb1c818'), '🔁️replica/📣️conflicts/🦀️.rs': ('e4140c7f3937', '5489dd9aa09b'), '🔁️replica/📣️conflicts/🧪️tests/🦀️.rs': ('dd9da76c20e8', 'ede3e7154e0b'), '🔁️replica/📣️conflicts/🧪️tests/🟦️.ts': ('6571051a8293', 'cfdf7b9ecb90'), '🔁️replica/🔄️engine-refresh/📦️packages/🦀️rust/Cargo.toml': ('29ae93495501', '102ba9cce967'), '🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs': ('d68dd2e18192', 'f84c5515ae1a'), '🔁️replica/🛬️engine-follow/📦️packages/🦀️rust/Cargo.toml': ('e2142663139c', 'd8c98af1473a'), '🔁️replica/🛬️engine-follow/🦀️.rs': ('be81ae7e78b5', '76a9873e310c'), '🔁️replica/⚙️engine/🧪️tests/🦀️.rs': ('05e6a66a75be', '1a1cd5cbb21f'), '🔁️replica/🧪️tests/🛡️base-guard.ts': ('5cc252f68557', '5d728ef4d6e7'), '🔁️replica/🧪️tests/🟦️.ts': ('308d807ebac6', '96e52f6aee98'), '🔁️replica/🧪️tests/🧫️fixtures/🛡️base-guard.json': ('60e845d4e5da', '0de61ce44fa7')}
LEDGER = {l.split()[1][2:]: l.split()[0] for l in open('/Users/ueli/.cache/semio/conflicts-scratch/batch-files.txt') if l.strip() and '🗜️compaction' not in l}
ORDER = ['🧬️schema', '📖️texts', 'Cargo.toml', '🌿️git', '📣️conflicts/🦀️.rs', '📣️conflicts/🟦️.ts', '🔒️holds', 'engine-follow/🦀️.rs', 'publish/🦀️.rs', '🧪️tests']
sha = lambda p: hashlib.sha256(open(p, 'rb').read()).hexdigest() if os.path.exists(p) else '-'
plan, bad = [], []
HOLD = [a for a in sys.argv[1:] if not a.startswith('--')]
for path in sorted(set(ENGINE) | set(LEDGER), key=lambda p: next((i for i, k in enumerate(ORDER) if k in p), len(ORDER))):
    if path in HOLD: continue
    new, live = sha(SW + path), sha(W + M + path)
    want = ENGINE.get(path, (None, LEDGER.get(path)))[1]
    if not new.startswith(want): bad.append((path, 'scratch copy is ' + new[:12] + ', expected ' + want)); continue
    if live == new or path in HOLD: continue
    base = ENGINE.get(path, (None,))[0]
    if base is not None and not live.startswith(base): bad.append((path, 'live moved: ' + live[:12] + ' instead of ' + base)); continue
    plan.append(path)
for p, why in bad: print('REFUSE', p, why)
for p in plan: print('LAND  ', p, sha(W + M + p)[:12], '->', sha(SW + p)[:12])
if bad or '--write' not in sys.argv: sys.exit(1 if bad else 0)
for i in range(0, len(plan), 5):
    for p in plan[i:i + 5]:
        data = open(SW + p, 'rb').read()
        if os.path.exists(W + M + p):
            with open(W + M + p, 'r+b') as f: f.write(data); f.truncate()
        else:
            os.makedirs(os.path.dirname(W + M + p), exist_ok=True); open(W + M + p, 'wb').write(data)
        print(time.strftime('%H:%M:%S'), 'landed', p, sha(W + M + p)[:12], flush=True)
    if i + 5 < len(plan): time.sleep(16)
