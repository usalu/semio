import pathlib, sqlite3, tomllib
root=pathlib.Path.cwd()
base=root/'🧰️framework/🛍️products/🦑️repo/🔨️modules'
owner=base/'📚️library/🏗️build/⌨️command/🛂️admission'
manifest=tomllib.loads((owner/'📦️packages/🦀️rust/Cargo.toml').read_text())
cli=base/'⌨️cli/🧭️repo-cli/🦀️.rs'
source=(owner/'🦀️.rs').read_text()
assert manifest['package']['name']=='semio-framework-repo-cli-build-request'
assert (owner/'📦️packages/🦀️rust'/manifest['lib']['path']).resolve()==(owner/'🦀️.rs').resolve()
assert 'semio-framework-repo-cli-launcher-context' in manifest['dependencies']
assert 'use semio_framework_repo_cli_launcher_context::{self as version, build_operation_index};' in source
assert 'pub(super)' not in source
assert 'use semio_framework_repo_cli_build_request as build_request;' in cli.read_text()
assert 'command/🛂️admission/🦀️.rs' not in cli.read_text()
db=sqlite3.connect(':memory:')
db.execute('create table symbols(name text primary key)')
for name in ['read','read_native','refuse','contract_refusal','release_private_caller']:
 assert 'pub fn '+name in source
 db.execute('insert into symbols values (?)',(name,))
assert db.execute('select count(*) from symbols').fetchone()[0]==5
print('build-request crate boundary: manifest, canonical CLI import and five public functions verified')
