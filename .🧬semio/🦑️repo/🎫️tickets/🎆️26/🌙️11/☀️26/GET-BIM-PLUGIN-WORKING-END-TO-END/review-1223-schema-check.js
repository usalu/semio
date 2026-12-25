const fs = require('fs'), path = require('path');
const NM = '/Users/ueli/Documents/semio/node_modules/';
const Parser = require(NM + 'web-tree-sitter');
const ROOT = '/Users/ueli/.frz/features1223';
const BIM = ROOT + '/✏️s/🔌️plugins/🏙️bim';

const walk = (d, o = []) => { for (const e of fs.readdirSync(d, { withFileTypes: true })) { const p = path.join(d, e.name); if (e.isDirectory()) { if (e.name !== 'target' && e.name !== 'node_modules') walk(p, o) } else if (e.name === 'Cargo.toml') o.push(p) } return o };

function manifest(f) {
  const t = fs.readFileSync(f, 'utf8'); let sec = '', m = { file: f, dir: path.dirname(f), deps: {}, dev: {}, lib: null, name: null };
  for (const line of t.split('\n')) {
    let h = line.match(/^\[(.+)\]\s*$/); if (h) { sec = h[1]; let s = sec.match(/^(dev-)?dependencies\.(.+)$/); if (s) (s[1] ? m.dev : m.deps)[s[2].replace(/"/g, '')] = {}; continue }
    let kv = line.match(/^([\w\-\.]+)\s*=\s*(.*)$/); if (!kv) continue;
    if (sec === 'package' && kv[1] === 'name') m.name = kv[2].replace(/"/g, '');
    if (sec === 'lib' && kv[1] === 'path') m.lib = kv[2].replace(/"/g, '');
    if (sec === 'dependencies' || sec === 'dev-dependencies' || /^target\..*dependencies$/.test(sec)) {
      const key = kv[1].split('.')[0]; const p = kv[2].match(/path\s*=\s*"([^"]+)"/), pk = kv[2].match(/package\s*=\s*"([^"]+)"/);
      (sec === 'dev-dependencies' ? m.dev : m.deps)[key] = { path: p && p[1], package: pk && pk[1], optional: /optional\s*=\s*true/.test(kv[2]), workspace: /workspace/.test(kv[1]) || /workspace\s*=\s*true/.test(kv[2]) };
    }
  }
  return m;
}

(async () => {
  await Parser.init();
  const Rust = await Parser.Language.load(NM + 'tree-sitter-wasms/out/tree-sitter-rust.wasm');
  const parser = new Parser(); parser.setLanguage(Rust);
  const cache = new Map();
  const parse = f => { if (!cache.has(f)) { const src = fs.readFileSync(f, 'utf8'); cache.set(f, parser.parse(src, undefined, { bufferSize: src.length * 4 + 1024 })) } return cache.get(f) };
  const crates = new Map();
  for (const f of walk(BIM)) { const m = manifest(f); if (m.name && m.lib) crates.set(m.name.replace(/-/g, '_'), m) }
  const rel = f => f.replace(BIM + '/🗿️artifacts/🏢️model/', '').replace('🏅️standards/🔖️1/', 'S/').replace('🪆️subsets/✳️any/', '');
  const problems = new Set();
  const report = (kind, f, n, msg) => problems.add(`${kind}\t${rel(f)}:${n ? n.startPosition.row + 1 : 0}\t${msg}`);

  const attrsOf = n => { const a = []; let p = n.previousNamedSibling; while (p && (p.type === 'attribute_item' || p.type === 'line_comment' || p.type === 'block_comment')) { if (p.type === 'attribute_item') a.push(p.text); p = p.previousNamedSibling } return a };
  const isTest = a => a.some(x => /#\[cfg\(.*\btest\b/.test(x) && !/not\(test\)/.test(x) && !/any\(test,\s*feature/.test(x));
  const vis = n => { const v = n.namedChildren.find(c => c.type === 'visibility_modifier'); return v ? v.text : '' };

  function newMod(name, parent, crate, file, v) { return { name, parent, crate, file, vis: v, items: new Map(), globs: [], macros: false, impls: [], bodies: [] } }
  function add(mod, name, it) { it.mod = mod; it.name = name; const k = (it.ns || 't') + name; if (!mod.items.has(k)) mod.items.set(k, it) }
  function useTree(n, prefix, out) {
    switch (n.type) {
      case 'use_as_clause': { const p = n.childForFieldName('path').text, al = n.childForFieldName('alias').text; out.push({ segs: [...prefix, ...p.split('::')].map(s => s.trim()), alias: al }); break }
      case 'use_wildcard': { const t = n.text.replace(/::\*$/, '').replace(/^\*$/, ''); out.push({ segs: [...prefix, ...(t ? t.split('::') : [])].map(s => s.trim()), glob: true }); break }
      case 'scoped_use_list': { const p = n.childForFieldName('path'); useTree(n.childForFieldName('list'), [...prefix, ...(p ? p.text.split('::').map(s => s.trim()) : [])], out); break }
      case 'use_list': for (const c of n.namedChildren) if (!c.type.includes('comment')) useTree(c, prefix, out); break;
      default: { const segs = [...prefix, ...n.text.split('::')].map(s => s.trim()); let alias = segs[segs.length - 1]; if (alias === 'self') { segs.pop(); alias = segs[segs.length - 1] } out.push({ segs, alias }) }
    }
  }
  function loadBody(mod, node, dir) {
    mod.bodies.push({ node, file: mod.file });
    for (const n of node.namedChildren) {
      const a = attrsOf(n); if (isTest(a)) continue;
      const nm = n.childForFieldName && n.childForFieldName('name');
      const v = vis(n);
      switch (n.type) {
        case 'mod_item': {
          const body = n.childForFieldName('body'); const pa = a.map(x => x.match(/#\[path\s*=\s*"([^"]*)"\]/)).find(Boolean);
          const cm = newMod(nm.text, mod, mod.crate, mod.file, v);
          if (body) loadBody(cm, body, path.join(dir, pa ? pa[1] : nm.text));
          else { let f = pa ? path.join(dir, pa[1]) : [path.join(dir, nm.text + '.rs'), path.join(dir, nm.text, 'mod.rs')].find(fs.existsSync); if (!f || !fs.existsSync(f)) { report('missing-file', mod.file, n, `mod ${nm.text} -> ${pa ? pa[1] : ''}`); cm.macros = true } else { cm.file = f; loadFile(cm, f) } }
          add(mod, nm.text, { kind: 'mod', vis: v, module: cm, node: n }); break;
        }
        case 'struct_item': case 'union_item': {
          const body = n.childForFieldName('body'); const it = { kind: 'struct', vis: v, node: n, file: mod.file, fields: null, arity: null, attrs: a };
          if (body && body.type === 'field_declaration_list') it.fields = body.namedChildren.filter(c => c.type === 'field_declaration').map(c => ({ name: c.childForFieldName('name').text, vis: vis(c), cfg: attrsOf(c).some(x => x.startsWith('#[cfg(')), type: c.childForFieldName('type').text }));
          else if (body) it.arity = body.namedChildren.filter(c => !['visibility_modifier', 'attribute_item', 'line_comment'].includes(c.type)).length;
          add(mod, nm.text, it); if (!it.fields) add(mod, nm.text, { kind: 'ctor', ns: 'v', vis: v, arity: it.arity }); break;
        }
        case 'enum_item': {
          const vs = new Map(); for (const c of n.childForFieldName('body').namedChildren.filter(c => c.type === 'enum_variant')) { const b = c.childForFieldName('body'); const vv = { fields: null, arity: null }; if (b && b.type === 'field_declaration_list') vv.fields = b.namedChildren.filter(x => x.type === 'field_declaration').map(x => ({ name: x.childForFieldName('name').text })); else if (b) vv.arity = b.namedChildren.filter(x => !['visibility_modifier', 'attribute_item', 'line_comment'].includes(x.type)).length; vs.set(c.childForFieldName('name').text, vv) }
          add(mod, nm.text, { kind: 'enum', vis: v, node: n, file: mod.file, variants: vs, attrs: a }); break;
        }
        case 'function_item': case 'function_signature_item': { const ps = n.childForFieldName('parameters').namedChildren.filter(c => c.type === 'parameter' || c.type === 'self_parameter'); add(mod, nm.text, { kind: 'fn', ns: 'v', vis: v, arity: ps.length, file: mod.file, node: n }); break }
        case 'trait_item': add(mod, nm.text, { kind: 'trait', vis: v, node: n }); break;
        case 'const_item': case 'static_item': add(mod, nm.text, { kind: 'const', ns: 'v', vis: v }); break;
        case 'type_item': add(mod, nm.text, { kind: 'type', vis: v }); break;
        case 'use_declaration': { const out = []; useTree(n.childForFieldName('argument'), [], out); for (const u of out) { u.vis = v; u.node = n; u.file = mod.file; if (u.glob) mod.globs.push(u); else if (u.alias !== '_') { add(mod, u.alias, { kind: 'use', vis: v, use: u }); } } break }
        case 'extern_crate_declaration': { const al = n.childForFieldName('alias'); add(mod, (al || nm).text, { kind: 'extern', vis: v, crateName: nm.text }); mod.crate.externs.set((al || nm).text, nm.text); break }
        case 'impl_item': mod.impls.push({ node: n, file: mod.file }); break;
        case 'macro_invocation': case 'expression_statement': mod.macros = true; break;
        case 'macro_definition': add(mod, nm.text, { kind: 'macro', ns: 'm', vis: v }); break;
      }
    }
  }
  function loadFile(mod, f) { const t = parse(f); if (t.rootNode.hasError()) report('syntax', f, null, 'parse error (tree-sitter)'); loadBody(mod, t.rootNode, path.dirname(f)) }

  for (const [cn, m] of crates) {
    m.externs = new Map(); m.root = newMod('crate', null, m, path.join(m.dir, m.lib), 'pub');
    if (!fs.existsSync(m.root.file)) { report('missing-lib', m.file, null, m.lib); continue }
    loadFile(m.root, m.root.file);
    for (const [k, d] of [...Object.entries(m.deps), ...Object.entries(m.dev)]) if (d.path) {
      const abs = path.resolve(m.dir, d.path);
      const live = abs.startsWith(ROOT) && !fs.existsSync(abs) ? abs.replace(ROOT, '/Users/ueli/Documents/semio') : abs;
      const cf = path.join(live, 'Cargo.toml');
      if (!fs.existsSync(cf)) report('dep-path', m.file, null, `${k} path missing ${d.path}`);
      else { const pn = (manifest(cf).name); if (pn !== (d.package || k)) report('dep-name', m.file, null, `${k} -> ${pn}`) }
    }
  }
  const ws = fs.readFileSync(BIM + '/🗿️artifacts/🏢️model/Cargo.toml', 'utf8');
  for (const [k, m] of crates) if (m.dir.startsWith(BIM + '/🗿️artifacts/🏢️model/') && !ws.includes('"' + path.relative(BIM + '/🗿️artifacts/🏢️model', m.dir) + '"')) report('workspace', m.file, null, 'not a member');

  // cycles
  const color = new Map(); const stack = [];
  const dfs = k => { color.set(k, 1); stack.push(k); for (const [d, v] of Object.entries(crates.get(k).deps)) { const t = (v.package || d).replace(/-/g, '_'); if (!crates.has(t)) continue; if (color.get(t) === 1) report('cycle', crates.get(k).file, null, [...stack.slice(stack.indexOf(t)), t].map(s => s.replace('semio_s_artifact_bim_model_', '')).join(' > ')); else if (!color.get(t)) dfs(t) } stack.pop(); color.set(k, 2) };
  for (const k of crates.keys()) if (!color.get(k)) dfs(k);

  const STD = new Set(['std', 'core', 'alloc']);
  const PRIM = new Set(['str', 'u8', 'u16', 'u32', 'u64', 'u128', 'usize', 'i8', 'i16', 'i32', 'i64', 'i128', 'isize', 'f32', 'f64', 'bool', 'char']);
  const external = { kind: 'external' };
  const visibleFrom = (it, from) => { const v = it.vis || ''; if (v.startsWith('pub(crate)') || v.startsWith('pub(in') ) return it.mod.crate === from.crate; if (v === 'pub') return true; if (v.startsWith('pub(super)')) { const s = it.mod.parent; let m = from; while (m) { if (m === s) return true; m = m.parent } return false } let m = from; while (m) { if (m === it.mod) return true; m = m.parent } return false };

  function lookup(mod, name, ns, from, seen) {
    const found = [];
    for (const p of ns ? [ns] : ['t', 'v']) { const it = mod.items.get(p + name); if (it) found.push(it) }
    if (found.length) return found[0];
    for (const g of mod.globs) {
      const key = mod.crate.name + '|' + g.file + g.segs.join('::') + name + (ns || ''); if (seen.has(key)) continue; seen.add(key);
      const t = resolve(g.segs, mod, seen);
      if (t === external || !t) continue;
      if (t.module) { const it = lookup(t.module, name, ns, from, seen); if (it && visibleFrom(it, mod)) return it }
      else if (t.kind === 'enum' && t.variants.has(name)) return { kind: 'variant', enum: t, variant: t.variants.get(name), name, vis: 'pub', mod: t.mod };
    }
    return null;
  }
  const openish = (mod, seen = new Set()) => { if (mod.macros) return true; return mod.globs.some(g => { const t = resolve(g.segs, mod, new Set()); if (t === external) return true; if (t && t.module && !seen.has(t.module)) { seen.add(t.module); return openish(t.module, seen) } return false }) };
  function follow(it, seen) {
    let i = 0;
    while (it && it.kind === 'use' && i++ < 20) { if (seen.has(it)) return external; seen.add(it); const r = resolve(it.use.segs, it.mod, seen, it); seen.delete(it); if (!r) return external; it = r }
    return it;
  }
  function resolve(segs, mod, seen, self, onFail) {
    let cur, i = 0; let s0 = segs[0];
    if (s0 === '') { s0 = segs[1]; i = 1 }
    const crate = mod.crate;
    const local = () => { for (const p of ['t', 'v']) { const it = mod.items.get(p + s0); if (it && it !== self && !(it.kind === 'use' && it.use.segs.length === 1 && it.use.segs[0] === s0)) return it } return null };
    const loc = s0 !== 'crate' && s0 !== 'self' && s0 !== 'super' ? local() : null;
    const extern = n => { if (crate.externs.has(n)) n = crate.externs.get(n); if (STD.has(n)) return external; const dk = n.replace(/_/g, '-'); const d = crate.deps[dk] || crate.dev[dk]; if (d) { const t = crates.get((d.package || dk).replace(/-/g, '_')); return t ? { kind: 'mod', module: t.root, mod: t.root, vis: 'pub' } : external } return null };
    if (s0 === 'crate') cur = { kind: 'mod', module: crate.root };
    else if (s0 === 'self') cur = { kind: 'mod', module: mod };
    else if (s0 === 'super') cur = { kind: 'mod', module: mod.parent };
    else if (s0 === 'Self') return external;
    else if (loc) cur = loc.kind === 'extern' ? extern(loc.crateName) || external : follow(loc, seen);
    else {
      cur = extern(s0);
      if (!cur) { const g = lookup(mod, s0, null, mod, seen); if (g) cur = follow(g, seen); else if (crate.externs.has(s0)) cur = extern(s0) || external; else if (PRIM.has(s0)) return external; else { if (onFail) onFail(s0, 0); return segs.length === 1 ? external : null } }
    }
    for (i = i + 1; i < segs.length; i++) {
      const n = segs[i];
      if (!cur || cur === external) return external;
      if (cur.module) {
        const m = cur.module;
        if (n === 'super') { cur = { kind: 'mod', module: m.parent }; continue }
        if (n === 'self') continue;
        let it = lookup(m, n, null, mod, seen);
        if (!it) { if (openish(m)) return external; if (onFail) onFail(n, i); return null }
        if (!visibleFrom(it, mod) && onFail) onFail(n, i, 'private');
        cur = follow(it, seen);
      } else if (cur.kind === 'enum') {
        if (cur.variants.has(n)) cur = { kind: 'variant', enum: cur, variant: cur.variants.get(n), name: n };
        else return { kind: 'assoc', owner: cur, name: n };
      } else if (cur.kind === 'struct' || cur.kind === 'trait' || cur.kind === 'type') return { kind: 'assoc', owner: cur, name: n };
      else return external;
    }
    return cur;
  }

  const textSegs = n => n.text.replace(/::<[\s\S]*>/g, '').replace(/<[\s\S]*>/g, '').split('::').map(s => s.trim());
  const short = s => s.replace(/semio_s_artifact_bim_model_/g, '').replace(/standards::v1::subsets::any::schema::/g, '');

  const generics = n => { const g = new Set(); let p = n; while (p) { const tp = p.childForFieldName && p.childForFieldName('type_parameters'); if (tp) for (const c of tp.namedChildren) { const m = c.text.match(/^(?:const\s+)?([A-Za-z_]\w*)/); if (m) g.add(m[1]) } p = p.parent } return g };

  function checkBodies(mod) {
    for (const b of mod.bodies) {
      const file = b.file;
      const visit = (n, scopeMod) => {
        if (n.type === 'mod_item') return;
        if (isTest(attrsOf(n))) return;
        if (n.type === 'use_declaration') {
          const out = []; useTree(n.childForFieldName('argument'), [], out);
          for (const u of out) { if (n.parent.type !== 'source_file' && n.parent.parent && n.parent.parent.type !== 'mod_item') { } resolve(u.segs, scopeMod, new Set(), null, (s, i, why) => report(why || 'unresolved', file, n, short(u.segs.join('::')) + ' @' + s)) }
          return;
        }
        if (n.type === 'token_tree' || n.type === 'attribute_item' || n.type === 'macro_definition') return;
        if ((n.type === 'scoped_identifier' || n.type === 'scoped_type_identifier') && !(n.parent.type === 'scoped_identifier' || n.parent.type === 'scoped_type_identifier' || n.parent.type === 'visibility_modifier')) {
          if (!n.text.startsWith('<')) {
            const segs = textSegs(n);
            if (!generics(n).has(segs[0])) resolve(segs, scopeMod, new Set(), null, (s, i, why) => { if (i > 0 || /^semio_/.test(s) || why || s === 'crate') report(why || 'unresolved', file, n, short(segs.join('::')) + ' @' + s) });
          }
        }
        if (n.type === 'struct_expression') {
          const nameN = n.childForFieldName('name'); const segs = textSegs(nameN);
          let t = segs[0] === 'Self' ? null : resolve(segs, scopeMod, new Set());
          const body = n.childForFieldName('body');
          let fields = t && t.kind === 'struct' ? t.fields : t && t.kind === 'variant' ? t.variant.fields : null;
          if (fields && body) {
            const have = [], rest = body.namedChildren.some(c => c.type === 'base_field_initializer');
            for (const c of body.namedChildren) { if (c.type === 'field_initializer') have.push((c.childForFieldName('field') || c.childForFieldName('name')).text); if (c.type === 'shorthand_field_initializer') have.push(c.text.replace(/^#\[[\s\S]*\]\s*/, '')) }
            const miss = fields.filter(f => !f.cfg && !have.includes(f.name)).map(f => f.name), extra = have.filter(h => !fields.some(f => f.name === h));
            if (!rest && miss.length) report('missing-fields', file, n, `${short(nameN.text)}: ${miss.join(',')}`);
            if (extra.length) report('unknown-fields', file, n, `${short(nameN.text)}: ${extra.join(',')}`);
          }
        }
        if (n.type === 'struct_pattern') {
          const nameN = n.childForFieldName('type'); const segs = textSegs(nameN);
          const t = resolve(segs, scopeMod, new Set());
          const fields = t && t.kind === 'struct' ? t.fields : t && t.kind === 'variant' ? t.variant.fields : null;
          if (fields) {
            const have = [], rest = /\.\.\s*\}$/.test(n.text);
            for (const c of n.namedChildren) if (c.type === 'field_pattern') { const x = c.childForFieldName('name') || c.namedChildren.find(y => y.type === 'shorthand_field_identifier'); if (x) have.push(x.text) }
            const miss = fields.filter(f => !f.cfg && !have.includes(f.name)).map(f => f.name), extra = have.filter(h => !fields.some(f => f.name === h));
            if (!rest && miss.length) report('missing-pat-fields', file, n, `${short(nameN.text)}: ${miss.join(',')}`);
            if (extra.length) report('unknown-fields', file, n, `${short(nameN.text)}: ${extra.join(',')}`);
          }
        }
        if (n.type === 'call_expression') {
          const fn = n.childForFieldName('function'); const args = n.childForFieldName('arguments').namedChildren.filter(c => !c.type.includes('comment') && c.type !== 'attribute_item').length;
          if (fn.type === 'scoped_identifier' || fn.type === 'identifier') {
            const segs = textSegs(fn);
            let shadow = false;
            if (segs.length === 1) { let p = n; while (p && p.type !== 'function_item') p = p.parent; shadow = p && new RegExp(`(let\\s+(mut\\s+)?${segs[0]}\\b)|(\\b${segs[0]}\\s*:)|(\\|[^|]*\\b${segs[0]}\\b[^|]*\\|)`).test(p.text) }
            if (!shadow) {
              let t = resolve(segs, scopeMod, new Set());
              if (segs.length === 1) { const it = lookup(scopeMod, segs[0], 'v', scopeMod, new Set()); if (it) t = follow(it, new Set()) }
              if (t && t.kind === 'fn' && t.arity !== args) report('arity', file, n, `${short(fn.text)} wants ${t.arity} got ${args}`);
              if (t && t.kind === 'variant' && t.variant.arity != null && t.variant.arity !== args) report('arity', file, n, `${short(fn.text)} wants ${t.variant.arity} got ${args}`);
            }
          }
        }
        if (n.type === 'match_expression') {
          const arms = n.childForFieldName('body').namedChildren.filter(c => c.type === 'match_arm');
          const covered = new Set(); let en = null, wild = false, bad = false;
          const pat = (p) => {
            if (!p) return;
            if (p.type === 'or_pattern') { p.namedChildren.forEach(pat); return }
            if (p.type === '_' || p.text === '_') { wild = true; return }
            if (p.type === 'identifier') { const t = resolve([p.text], scopeMod, new Set()); if (t && t.kind === 'variant') { en = t.enum; covered.add(t.name) } else wild = true; return }
            let head = p.type === 'scoped_identifier' ? p : p.type === 'tuple_struct_pattern' ? p.childForFieldName('type') : p.type === 'struct_pattern' ? p.childForFieldName('type') : null;
            if (!head) { bad = true; return }
            const segs = textSegs(head); let t;
            if (segs[0] === 'Self') { let q = n; while (q && q.type !== 'impl_item') q = q.parent; if (q) { t = resolve([...textSegs(q.childForFieldName('type')), ...segs.slice(1)], scopeMod, new Set()) } } else t = resolve(segs, scopeMod, new Set());
            if (t && t.kind === 'variant') { en = t.enum; covered.add(t.name) } else bad = true;
          };
          for (const a of arms) { const mp = a.childForFieldName('pattern'); if (mp.childForFieldName('condition')) continue; const p = mp.namedChildren[0] || mp.child(0); pat(p) }
          if (en && !wild && !bad) { const miss = [...en.variants.keys()].filter(v => !covered.has(v)); if (miss.length) report('non-exhaustive', file, n, `${en.name}: ${miss.slice(0, 12).join(',')}${miss.length > 12 ? ' …' + miss.length : ''}`) }
        }
        for (const c of n.namedChildren) visit(c, scopeMod);
      };
      for (const c of b.node.namedChildren) visit(c, mod);
    }
    for (const it of mod.items.values()) if (it.kind === 'mod' && it.module) checkBodies(it.module);
  }
  for (const m of crates.values()) checkBodies(m.root);
  if (process.env.ATTR) { problems.clear(); for (const [cn, m] of crates) { const files = new Set(); const collect = mod => { for (const b of mod.bodies) files.add(b.file); for (const it of mod.items.values()) if (it.kind === 'mod' && it.module) collect(it.module) }; collect(m.root);
    for (const f of files) { const t = fs.readFileSync(f, 'utf8').replace(/\/\/.*$/gm, ''); const heads = new Set(); for (const x of t.replace(/"(?:\\.|[^"\\])*"/g, '""').matchAll(/(?<![\w:}])(?:::)?(dsl|protocol|value_derive|pack)::[\w{<]/g)) if (!new RegExp('\\b(mod|as)\\s+' + x[1] + '\\b|::' + x[1] + '\\s*[;,}]|::\\{[^}]*\\b' + x[1] + '\\b').test(t)) heads.add(x[1]); for (const a of t.match(/#\[(derive|canonical_json|mutation_leaf|retire_owned|value|dsl|mutations)[\s\S]*?\]\s*$/gm) || []) for (const x of a.matchAll(/(?<![\w:])(?:::)?([a-z_][a-z0-9_]*)::\w/g)) heads.add(x[1]);
      for (const h of heads) { const n = m.externs.get(h) || h; if (['std','core','crate','self','super','serde'].includes(n)) continue; const d = n.replace(/_/g, '-'); if (!m.deps[d]) report('attr-dep', f, null, cn.replace('semio_s_artifact_bim_model_','') + ' lacks ' + h) } } } }
  console.log([...problems].sort().join('\n'));
  console.error(problems.size, 'findings,', crates.size, 'crates');
})();
