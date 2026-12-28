"""Adds the `restoring` member to every payload that carries a reference, and makes only inverses set it."""
import json, re, collections
B = '🧬️schema/🧬️mutations/'
CS = 'crate::standards::v2_0::subsets::any::schema::modules::mutation_support::top_level_collections'
LEAVES = ['🎨️texture/📝️change', '💎️material/🧵️change-texture', '🎞️animation/🛤️change-channel', '🎞️animation/📈️change-sampler', '🦴️skin/📝️change', '🖼️image/📝️change',
  '🏗️node-mesh/🔗️bind', '📷️node-camera/🔗️bind', '🩻️node-skin/🔗️bind', '🧱️primitive/🔗️bind', '🔢️primitive/🔗️bind', '🔤️primitive/🔗️bind', '🎚️morph/🔗️bind', '🏠️default-scene/🔗️bind', '🌿️node-child/🔗️bind', '🌲️scene-root/🔗️bind',
  '🌳️node/🌱️create', '🕸️mesh/🌱️create', '🔺️primitive/🌱️create', '💎️material/🌱️create', '🎨️texture/🌱️create', '🖼️image/🌱️create', '🦴️skin/🌱️create', '🎞️animation/🌱️create', '📐️accessor/🌱️create', '🪟️buffer-view/🌱️create', '🎬️scene/🌱️create', '🧬️morph/🌱️create']

def read(p): return open(p).read()
def write(p, s): open(p, 'w').write(s)
def sub(p, a, b, c=1):
    s = read(p); assert s.count(a) == c, (p, a, s.count(a)); write(p, s.replace(a, b))

for leaf in LEAVES:
    base = B + leaf + '/'
    rs = read(base + '🦀️.rs')
    m = re.search(r'pub struct (Gltf\w+Payload) \{\n(.*?)\n\}', rs, re.S); assert m, leaf
    name = m.group(1)
    if 'pub restoring: bool' not in rs:
        rs = rs[:m.end(2)] + '\n    #[value(default, skip_serializing_if = "std::ops::Not::not")]\n    pub restoring: bool,' + rs[m.end(2):]
        write(base + '🦀️.rs', rs)

    path = base + '🧬️schema/🔣️.json'
    schema = json.loads(read(path), object_pairs_hook=collections.OrderedDict)
    order = max([p.get('x-semio-ui', {}).get('order', 0) for p in schema['properties'].values()] + [0]) + 10
    schema['properties']['restoring'] = {'type': 'boolean', 'x-semio-ui': {'widget': 'toggle', 'label': {'en': 'Restores an earlier state', 'de': 'Stellt einen früheren Stand wieder her'},
        'description': {'en': 'Set only by undo: the references are taken as they were.', 'de': 'Setzt nur das Rückgängigmachen: die Verweise gelten, wie sie waren.'}, 'group': 'value', 'order': order}}
    if 'restoring' not in json.loads(read(path))['properties']:
        write(path, json.dumps(schema, indent=2, ensure_ascii=False) + '\n')
    members = [key for key in schema['properties'] if key != 'restoring']
    snake = lambda key: re.sub(r'(?<!^)(?=[A-Z])', '_', key).lower()

    s = read(base + '🛰️.proto')
    if not re.search(r'message %sV1 \{' % name, s):
        fields = ''.join('  uint64 %s = %d;\n' % (snake(key), at + 1) for at, key in enumerate(members))
        at = s.index('message ')
        s = s[:at] + 'message %sV1 {\n%s}\n' % (name, fields) + s[at:]
    m = re.search(r'message %sV1 \{(.*?)\}' % name, s, re.S)
    number = max([int(n) for n in re.findall(r'= (\d+);', m.group(1))] + [0]) + 1
    body = m.group(1).rstrip()
    if 'restoring' not in m.group(1): s = s[:m.start(1)] + body + ('\n  bool restoring = %d;\n' % number if '\n' in m.group(1) else ' bool restoring = %d; ' % number) + s[m.end(1):]
    write(base + '🛰️.proto', s)

    s = read(base + '🔗️.graphql')
    if not re.search(r'input %sV1 \{' % name, s):
        fields = ''.join('  %s: Int!\n' % key for key in members)
        at = s.index('type ')
        s = s[:at] + 'input %sV1 {\n%s}\n' % (name, fields) + s[at:]
    m = re.search(r'input %sV1 \{(.*?)\}' % name, s, re.S)
    body = m.group(1).rstrip()
    if 'restoring' not in m.group(1): s = s[:m.start(1)] + body + ('\n  restoring: Boolean\n' if '\n' in m.group(1) else ' restoring: Boolean ') + s[m.end(1):]
    write(base + '🔗️.graphql', s)

    s = read(base + '🟦️.ts')
    if 'restoring' in s:
        continue
    m = re.search(r'export interface %s \{(.*?)\n?\}' % name, s, re.S); assert m, leaf
    s = s[:m.start(1)] + m.group(1).rstrip() + '\n  restoring?: boolean;\n' + s[s.index('}', m.start(1)):]
    m = re.search(r'gltfWireObject<%s>\(\{(.*)\}\);' % name, s); assert m, leaf
    s = s[:m.end(1)].rstrip() + ', restoring: gltfWireOptional(gltfWireBoolean) ' + s[m.end(1):]
    m = re.search(r'import \{([^}]*)\} from "\.\./\.\./\.\./📸️snapshot/🟦️\.ts";', s); assert m, leaf
    names = sorted(set([n.strip() for n in m.group(1).split(',') if n.strip()] + ['gltfWireBoolean', 'gltfWireOptional']))
    s = s[:m.start(1)] + ' ' + ', '.join(names) + ' ' + s[m.end(1):]
    write(base + '🟦️.ts', s)

# plans: a restoring payload skips the checks of the references it writes
def rs(x): return B + x + '/🦀️.rs'
def wrap(p, first, lines, indent='    '):
    """Encloses `lines` consecutive source lines starting with `first` in `if !<p>.restoring`."""
    s = read(p[0]).split('\n'); at = [i for i, l in enumerate(s) if l.strip().startswith(first)]; assert len(at) == 1, (p, first, len(at))
    i = at[0]
    s[i:i + lines] = [indent + 'if !%s.restoring {' % p[1]] + ['    ' + l for l in s[i:i + lines]] + [indent + '}']
    write(p[0], '\n'.join(s))

wrap((rs('🎨️texture/📝️change'), 'p'), 'if let Some(source) = p.source', 6)
sub(rs('💎️material/🧵️change-texture'), 'if let Some(binding) = &p.binding {', 'if let Some(binding) = p.binding.as_ref().filter(|_| !p.restoring) {')
p = rs('🎞️animation/🛤️change-channel')
wrap((p, 'p'), 'checked_index(p.sampler', 1)
sub(p, 'if let Some(node) = p.node {', 'if let Some(node) = p.node.filter(|_| !p.restoring) {')
p = rs('🎞️animation/📈️change-sampler')
wrap((p, 'p'), 'checked_index(p.input', 2)
p = rs('🦴️skin/📝️change')
sub(p, 'if current.joints != p.joints {', 'if !p.restoring && current.joints != p.joints {')
sub(p, 'if let Some(skeleton) = p.skeleton {', 'if let Some(skeleton) = p.skeleton.filter(|_| !p.restoring) {')
sub(p, 'if let Some(accessor) = p.inverse_bind_matrices {', 'if let Some(accessor) = p.inverse_bind_matrices.filter(|_| !p.restoring) {')
sub(rs('🖼️image/📝️change'), 'if let Some(view) = p.buffer_view {', 'if let Some(view) = p.buffer_view.filter(|_| !p.restoring) {')
for leaf, line in [('🏗️node-mesh/🔗️bind', 'checked_index(payload.mesh'), ('📷️node-camera/🔗️bind', 'checked_index(payload.camera'), ('🩻️node-skin/🔗️bind', 'checked_index(payload.skin'),
                   ('🧱️primitive/🔗️bind', 'checked_index(payload.material'), ('🔤️primitive/🔗️bind', 'checked_index(payload.accessor'), ('🎚️morph/🔗️bind', 'checked_index(payload.accessor')]:
    wrap((rs(leaf), 'payload'), line, 1)
p = rs('🔢️primitive/🔗️bind')
sub(p, 'checked_index(payload.accessor, base.document.accessors.len(), "document/accessors")?;', 'if payload.restoring {\n        return Ok(());\n    }\n    checked_index(payload.accessor, base.document.accessors.len(), "document/accessors")?;')
sub(rs('🏠️default-scene/🔗️bind'), 'if payload.scene >= base.document.scenes.len() {', 'if !payload.restoring && payload.scene >= base.document.scenes.len() {')
p = rs('🌿️node-child/🔗️bind')
sub(p, 'checked_index(payload.child, base.document.nodes.len(), "document/nodes")?;\n    checked_position(payload.position, base.document.nodes[payload.parent].children.len(), "document/nodes/children")?;',
       'checked_position(payload.position, base.document.nodes[payload.parent].children.len(), "document/nodes/children")?;\n    if payload.restoring {\n        return Ok(());\n    }\n    checked_index(payload.child, base.document.nodes.len(), "document/nodes")?;')
p = rs('🌲️scene-root/🔗️bind')
sub(p, 'checked_index(payload.node, base.document.nodes.len(), "document/nodes")?;\n    checked_position(payload.position, base.document.scenes[payload.scene].nodes.len(), "document/scenes/nodes")?;',
       'checked_position(payload.position, base.document.scenes[payload.scene].nodes.len(), "document/scenes/nodes")?;\n    if payload.restoring {\n        return Ok(());\n    }\n    checked_index(payload.node, base.document.nodes.len(), "document/nodes")?;')
# removing a dangling entry is a repair
sub(rs('🌿️node-child/✂️unbind'), '    checked_index(payload.child, base.document.nodes.len(), "document/nodes")?;\n', '')
sub(rs('🌲️scene-root/✂️unbind'), '    checked_index(payload.node, base.document.nodes.len(), "document/nodes")?;\n', '')
for leaf, member in [('🌳️node', 'node'), ('🕸️mesh', 'mesh'), ('🔺️primitive', 'primitive'), ('💎️material', 'material'), ('🎨️texture', 'texture'), ('🖼️image', 'image'), ('🦴️skin', 'skin'), ('🎞️animation', 'animation'), ('📐️accessor', 'accessor'), ('🪟️buffer-view', 'buffer_view'), ('🎬️scene', 'scene'), ('🧬️morph', 'target')]:
    sub(rs(leaf + '/🌱️create'), 'if let Some(record) = &payload.%s {' % member, 'if let Some(record) = payload.%s.as_ref().filter(|_| !payload.restoring) {' % member)
sub(rs('🧬️morph/🌱️create'), 'if base.document.meshes[payload.mesh].primitives.len() != 1 ||', 'if !payload.restoring && base.document.meshes[payload.mesh].primitives.len() != 1 || !payload.restoring &&') if False else None
p = rs('🧬️morph/🌱️create')
s = read(p); s, n = re.subn(r'if (base\.document\.meshes\[payload\.mesh\]\.primitives\.len\(\) != 1 \|\| !base\.document\.meshes\[payload\.mesh\]\.weights\.is_empty\(\)) \{', r'if !payload.restoring && (\1) {', s); assert n == 1; write(p, s)

# inverses: true exactly when the written reference could not be checked
def mark(leaf, needle, value, count=1):
    """In the inverse of `leaf`, the literal holding `needle` restores when `value`."""
    p = rs(leaf); s = read(p); head, sep, tail = s.partition('pub fn inverse<Op>'); assert sep, leaf
    pattern = re.compile(r'restoring: false, (?=[^{}]*?%s)' % re.escape(needle))
    tail, n = pattern.subn('restoring: %s, ' % value, tail); assert n == count, (leaf, needle, n)
    write(p, head + sep + tail)
D = 'base.document'
for leaf, field, family in [('🏗️node-mesh', 'mesh', 'meshes'), ('📷️node-camera', 'camera', 'cameras'), ('🩻️node-skin', 'skin', 'skins'), ('🧱️primitive', 'material', 'materials'), ('🏠️default-scene', 'scene', 'scenes')]:
    for op in ['🔗️bind', '✂️unbind']:
        mark(leaf + '/' + op, '%s: current' % field, 'current >= %s.%s.len()' % (D, family))
indices = '!base.document.accessors.get(current).is_some_and(|record| record.kind == GltfAccessorType::Scalar && record.component_type != GltfComponentType::Float)'
for op in ['🔗️bind', '✂️unbind']:
    mark('🔢️primitive/' + op, 'accessor: current', indices)
mark('🔤️primitive/✂️unbind', 'accessor }', 'accessor >= %s.accessors.len()' % D)
mark('🎚️morph/✂️unbind', 'accessor }', 'accessor >= %s.accessors.len()' % D)
mark('🌿️node-child/✂️unbind', 'position: index', 'p.child >= %s.nodes.len() || p.child == p.parent || %s.nodes[p.parent].children.iter().filter(|child| **child == p.child).count() > 1' % (D, D))
mark('🌲️scene-root/✂️unbind', 'position: index', 'p.node >= %s.nodes.len() || %s.scenes[p.scene].nodes.iter().filter(|node| **node == p.node).count() > 1' % (D, D))
past = lambda value, family: '%s.is_some_and(|index| index >= %s.%s.len())' % (value, D, family)
def change(leaf, expression):
    p = rs(leaf); s = read(p); head, sep, tail = s.partition('pub fn inverse<Op>'); assert tail.count('restoring: false, ') == 1, leaf
    write(p, head + sep + tail.replace('restoring: false, ', 'restoring: %s, ' % expression))
change('🎨️texture/📝️change', past('current.source', 'images') + ' || ' + past('current.sampler', 'samplers'))
change('💎️material/🧵️change-texture', 'bound_texture(material, p.slot).is_some_and(|info| info.index >= base.document.textures.len())')
change('🎞️animation/🛤️change-channel', 'current.sampler >= base.document.animations[p.animation].samplers.len() || ' + past('current.target.node', 'nodes'))
change('🎞️animation/📈️change-sampler', 'current.input >= base.document.accessors.len() || current.output >= base.document.accessors.len()')
change('🦴️skin/📝️change', 'current.joints.iter().any(|joint| *joint >= base.document.nodes.len()) || %s || %s' % (past('current.skeleton', 'nodes'), past('current.inverse_bind_matrices', 'accessors')))
change('🖼️image/📝️change', past('base.document.images[p.image].buffer_view', 'buffer_views'))
for family, check, record in [('🌳️node', 'check_node', 'nodes'), ('🕸️mesh', 'check_mesh', 'meshes'), ('💎️material', 'check_material', 'materials'), ('🎨️texture', 'check_texture', 'textures'), ('🖼️image', 'check_image', 'images'), ('🦴️skin', 'check_skin', 'skins'), ('🎞️animation', 'check_animation', 'animations'), ('📐️accessor', 'check_accessor', 'accessors'), ('🪟️buffer-view', 'check_buffer_view', 'buffer_views'), ('🎬️scene', 'check_scene', 'scenes')]:
    at = 'p.index, ' if check == 'check_node' else ''
    value = '%s::%s(&base.document.%s[p.index], %s&%s::GltfLengths::of(base)).is_err()' % (CS, check, record, at, CS)
    p = rs(family + '/🗑️delete'); s = read(p)
    s, n = re.subn(r'(create_%s::Gltf\w+Payload \{ )restoring: false, ' % check[6:], lambda m: m.group(1) + 'restoring: %s, ' % value, s); assert n == 1, (family, n)
    write(p, s)
for leaf, check, record in [('🔺️primitive/🗑️delete', 'check_primitive', 'base.document.meshes[p.mesh].primitives[p.primitive]'), ('🧬️morph/🗑️delete', 'check_target', 'base.document.meshes[p.mesh].primitives[p.primitive].targets[p.target]')]:
    extra = '' if check == 'check_primitive' else ' || base.document.meshes[p.mesh].primitives.len() != 1 || !base.document.meshes[p.mesh].weights.is_empty()'
    p = rs(leaf); s = read(p)
    s, n = re.subn(r'restoring: false, ', 'restoring: %s::%s(&%s, &%s::GltfLengths::of(base)).is_err()%s, ' % (CS, check, record, CS, extra), s); assert n == 1, (leaf, n)
    write(p, s)
