from pathlib import Path
base=Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d")
old=base/"🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust"
new=old.parent/"🦀️core"
mirror=(old/"🪞️mirror/🦀️.rs").read_text()
a=mirror.index('                    #[path = "."]\n                    pub mod preparation')
b=mirror.index('                    #[path = "."]\n                    pub mod mutations')
c=mirror.index('                #[path = "."]\n                pub mod io')
d=mirror.rindex('            }\n        }\n    }\n}')
assert a<b<c<d
core=mirror[:a]+mirror[b:]
parent=mirror[:b]+'                    pub use semio_s_artifact_puzzle_2d_mutation_core::standards::v1::subsets::any::schema::mutations;\n                }\n'+ '                pub use semio_s_artifact_puzzle_2d_mutation_core::standards::v1::subsets::any::io;\n'+mirror[d:]
manifest=(old/"Cargo.toml").read_text()
assert 'name = "semio-s-artifact-puzzle-2d-mutations"' in manifest
core_manifest=manifest.replace('name = "semio-s-artifact-puzzle-2d-mutations"','name = "semio-s-artifact-puzzle-2d-mutation-core"').split('[[test]]')[0]
old_manifest=manifest.replace('[dependencies]\n','[dependencies]\nsemio-s-artifact-puzzle-2d-mutation-core = { path = "../🦀️core" }\n',1).replace('testkit = [','testkit = ["semio-s-artifact-puzzle-2d-mutation-core/testkit", ',1)
workspace=base/"Cargo.toml"; ws=workspace.read_text()
member='    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust",'
assert ws.count(member)==1 and not new.exists()
ws=ws.replace(member,member+'\n'+member.replace('🦀️rust','🦀️core'),1)
new.joinpath("🪞️mirror").mkdir(parents=True)
(new/"🦀️.rs").write_text((old/"🦀️.rs").read_text())
(new/"🪞️mirror/🦀️.rs").write_text(core)
(new/"Cargo.toml").write_text(core_manifest)
(old/"🪞️mirror/🦀️.rs").write_text(parent)
(old/"Cargo.toml").write_text(old_manifest)
workspace.write_text(ws)
