"""🧪 Independently exercise restart proposal fixture as a SQL truth table."""
from pathlib import Path
import hashlib,json,sqlite3
T=Path(__file__).parent;fixture=json.loads((T/'native-restart-authority.cases.json').read_text());db=sqlite3.connect(':memory:')
for row in fixture['cases']:
 got=db.execute("select case when not ? or not ? then 'idle' when ?='legacy' then 'restart' when ? and ? and ? then 'restart' else 'pending' end",(row['cachedOk'],row['due'],row['mode'],row['authorityCurrent'],row['digestMatches'],row['binaryMatches'])).fetchone()[0]
 assert got==row['expected'],row['name']
base=Path('🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica')
pins={'🛟️supervisor/🦀️.rs':'83e171db838254718f0d17b7e5843d3dda49c9c1aef4f3f97f95e963e36d82f1','🏃️daemon/🛟️supervise/🦀️.rs':'ea2c118fac0034cb193992b5306298acdab7f3e9d3f9e6c4d939c1cceca09675','🏃️daemon/🛡️fleet/🦀️.rs':'01953e539c7fe06f2c236c00b94a2f3937550995cf297930cb2dd4c9bcffd76b'}
for name,want in pins.items():assert hashlib.sha256((base/name).read_bytes()).hexdigest()==want,name
watch=(base/'🛟️supervisor/🦀️.rs').read_text();fleet=(base/'🏃️daemon/🛡️fleet/🦀️.rs').read_text();assert 'if !verdict.ok || verdict.digest != adopt.digest' in watch and 'Action::Restart' in watch;assert 'struct Done { notices: Vec<Value>, restart: bool }' in fleet and 'if done.restart { self.restart = true; }' in fleet
print(json.dumps({'model':'independent-sqlite','cases':len(fixture['cases']),'threeSourcePins':'matched','allMatched':True}))
