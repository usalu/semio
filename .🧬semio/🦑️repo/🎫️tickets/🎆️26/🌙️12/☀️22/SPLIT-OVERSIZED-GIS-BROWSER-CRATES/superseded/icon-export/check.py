import pathlib, re
root = pathlib.Path('/Users/ueli/Documents/semio'); tree = pathlib.Path(__file__).parent / 'tree'
E = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
H = E + '🖼️IconRenderHost/'; W = H + '🎯️targets/🧊️wgpu/'
def read(p): return ((tree / p) if (tree / p).exists() else root / p).read_text()
svg = [W + '📤️export/📐️svg/🦀️.rs'] + [W + '📤️export/📐️svg/%s/🦀️.rs' % d for d in ('✏️candidates','🧊️brep-lines','🗂️layers','🧱️model','📝️output','🎨️paint','🎥️view')]
moved = svg + [E + '🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/📐️request/🦀️.rs', W + '🖊️drawing/🛂️validation/🦀️.rs', W + '🖊️drawing/🦀️.rs']
kept = [W + '📤️export/' + p for p in ('🦀️.rs','🎬️scene/🦀️.rs','🎬️scene/📦️asset-source/🦀️.rs','🧊️gpu/🦀️.rs','🖼️preview/🦀️.rs','🖼️preview/📐️extent/🦀️.rs','📷️png/🦀️.rs','🖍️raster/🦀️.rs')]
def externals(files):
    found = set()
    for p in files:
        found |= set(re.findall(r'(?<![A-Za-z0-9_:])([a-z_][a-z0-9_]*)::', read(p)))
    return sorted(found)
print('new roots', externals(moved)); print('old roots', externals(kept))
for p in kept:
    for n in ('validate_request','ValidatedIconExportRequest','IconExportFormat','IconSvgExport','IconSvgParts','IconSvgModel','IconSvgRejected','IconRenderFormat','IconRenderLayerMappingFields','IconRenderRequestFields'):
        t = read(p)
        if re.search(r'\b%s\b' % n, t) and not re.search(r'use [^;]*\b%s\b[^;]*;' % n, t): print('unimported', n, p)
for p in (H+'🧪️tests/📤️svg-export/🦀️.rs', H+'🧪️tests/📤️svg-subject/🦀️.rs'):
    t = read(p); imports = ' '.join(re.findall(r'^(?:pub )?use [^;]+;', t, re.M))
    for n in ('World3dEdgeLayer','World3dMeshAsset','World3dSourceLayers','World3dMeshAppearance','World3dPrimitiveMaterial','Mesh3dField','Mesh3dSchema','mesh3d_allocate_step','mesh3d_begin','mesh3d_seal','mesh3d_write_edge','mesh3d_write_u32','mesh3d_write_vec3','mesh3d_write_vec4','SceneAuthoredMaterial3d','SceneMaterialAlpha3d','IconSvgExport','IconSvgModel','IconSvgParts'):
        body = re.sub(r'^(?:pub )?use [^;]+;', '', t, flags=re.M)
        used, imported = bool(re.search(r'\b%s\b' % n, body)), bool(re.search(r'\b%s\b' % n, imports))
        if used != imported: print('mismatch', n, 'used' if used else 'unused', p.split('/')[-2])
