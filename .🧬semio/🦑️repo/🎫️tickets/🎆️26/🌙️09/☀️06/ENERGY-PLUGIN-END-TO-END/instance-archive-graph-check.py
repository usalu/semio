"""🔎 Prove the detached archive split's path-dependency closure and source bytes."""
from pathlib import Path
import tomllib

HERE=Path(__file__).resolve().parent
ROOT=HERE.parents[6]
BASE=ROOT/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance'
WORK=tomllib.loads((ROOT/'Cargo.toml').read_text())
INHERITED=WORK['workspace'].get('dependencies',{})
START=[ROOT/'🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/Cargo.toml',ROOT/'🧰️framework/🔨️modules/🌱️value/📦️packages/🦀️rust/Cargo.toml',ROOT/'🧰️framework/🔨️modules/🎒️pack/🔤️json/📦️packages/🦀️rust/Cargo.toml']
LEAVES=['🦀️.rs','🔌️plugin-app-impl/🦀️.rs','📥️staging/🏗️ctx-builders/🦀️.rs','📥️staging/📨️dispatch/🦀️.rs','📥️staging/🚪️ingress/🦀️.rs','📥️staging/🧬️composer-api/🦀️.rs','📥️staging/🧬️composer-api/📖️root-read.rs','🔌️plugin-app-impl/📦️archive-member-byte-references.rs','🔌️plugin-app-impl/🕹️ephemeral-interaction/🦀️.rs','🔌️plugin-app-impl/🎞️media-transfer/🦀️.rs','🔌️plugin-app-impl/🎟️picker-publication/🦀️.rs','🔌️plugin-app-impl/🎟️natural-publication/🦀️.rs','🔌️plugin-app-impl/📐️description/🦀️.rs']

def deps(doc):
    groups=[doc]
    groups.extend(doc.get('target',{}).values())
    for group in groups:
        for kind in ('dependencies','build-dependencies'):
            for alias,spec in group.get(kind,{}).items():
                yield kind,alias,spec

def main():
    stack=list(START); seen={}; edges=[]; registry=set(); inherited=[]
    while stack:
        manifest=stack.pop().resolve()
        if manifest in seen: continue
        d=tomllib.loads(manifest.read_text())
        name=d['package']['name']; seen[manifest]=name
        assert name!='semio-plugin-instance-app', manifest
        for kind,alias,spec in deps(d):
            if isinstance(spec,str): registry.add(alias); continue
            origin=manifest.parent
            if spec.get('workspace'):
                workspace=d['package'].get('workspace')
                candidates=([manifest.parent/workspace] if workspace else list(manifest.parent.parents))
                found=None
                for candidate in candidates:
                    file=candidate/'Cargo.toml'
                    if file.is_file():
                        wd=tomllib.loads(file.read_text()).get('workspace',{})
                        if 'dependencies' in wd and alias in wd['dependencies']:
                            found=(candidate,wd['dependencies'][alias]); break
                assert found,(manifest,alias)
                origin,spec=found; inherited.append((name,alias))
                if isinstance(spec,str): registry.add(alias); continue
            if 'path' in spec:
                target=(origin/spec['path']/'Cargo.toml').resolve()
                assert target.is_file(),(manifest,alias,target)
                edges.append((name,kind,alias,str(target.relative_to(ROOT))))
                stack.append(target)
            else: registry.add(alias)
    patch=(HERE/'instance-archive-split.patch').read_text()
    start='*** Add File: 🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📦️archive-references/🦀️.rs\n'
    end='*** Add File:'
    section=patch.split(start,1)[1].split(end,1)[0]
    helper='\n'.join(line[1:] for line in section.splitlines() if line.startswith('+'))+'\n'
    old='#[path = "📦️archive-member-byte-references.rs"]\nmod archive_member_byte_references;\n'
    before=sum((BASE/p).stat().st_size for p in LEAVES)
    impl=(BASE/LEAVES[1]).read_text()
    assert impl.count(old)==1 and impl.count('use archive_member_byte_references::')==1
    after=before-(BASE/LEAVES[7]).stat().st_size-len(old.encode())+len('semio_plugin_instance_archive_references'.encode())-len('archive_member_byte_references'.encode())
    print('runtime/build reachable manifests:',len(seen),'path edges:',len(edges),'workspace inherited:',len(inherited),'registry names:',len(registry))
    print('start owners:',', '.join(seen[p.resolve()] for p in START))
    print('instance app reachable: no; all target-specific dependencies and optional dependencies conservatively included')
    print('source before:',before,'after:',after,'helper:',len(helper.encode()),'headroom:',262144-after)
    print('helper test scope: serde_json registry dev dependency; existing test fixture paths in sibling module')
    print('workspace inherited references:',', '.join(f'{a}:{b}' for a,b in sorted(inherited)))
    print('closure package names:',', '.join(sorted(seen.values())))
    assert after<262144

if __name__=='__main__': main()
