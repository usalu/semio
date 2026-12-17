from pathlib import Path
from difflib import unified_diff
changes=[["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️effects.wit","  record load-document-effect {\n    doc-pack: pack,\n    spr: pack,\n  }","  enum document-replacement-intent { replace-only, replace-and-persist }\n  record load-document-effect {\n    doc-pack: pack,\n    spr: pack,\n    intent: document-replacement-intent,\n  }"],["🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧬️schema/📜️effects.wit","  record load-operation-document-effect {\n    doc-pack: pack,\n    spr: pack,\n    origin: typed-operation-result-token,\n  }","  record load-operation-document-effect {\n    doc-pack: pack,\n    spr: pack,\n    origin: typed-operation-result-token,\n    intent: document-replacement-intent,\n  }"],["🧰️framework/🔨️modules/🎠️kernel/⚡️effect/🟦️.ts","readonly spr: readonly number[] }; readonly operationOrigin?","readonly spr: readonly number[]; readonly intent: \"replace-only\" | \"replace-and-persist\" }; readonly operationOrigin?"],["🧰️framework/🔨️modules/🎭️actor/🖼️wire-turn/🟦️.ts","    case \"load-document\":\n      return { loadDocument: { pack: Array.from(coerceWireBytes(val.docPack)), spr: Array.from(coerceWireBytes(val.spr)) } };","    case \"load-document\":\n      if (val.intent !== \"replace-only\" && val.intent !== \"replace-and-persist\") throw new Error(\"host-effect.replacement-intent-invalid\");\n      return { loadDocument: { pack: Array.from(coerceWireBytes(val.docPack)), spr: Array.from(coerceWireBytes(val.spr)), intent: val.intent } };"]]
original={}
updated={}
for filename,old,new in changes:
    path=Path(filename)
    if filename not in original:
        original[filename]=path.read_text()
        updated[filename]=original[filename]
    assert updated[filename].count(old)==1, filename
    updated[filename]=updated[filename].replace(old,new)
patch=''.join(''.join(unified_diff(original[f].splitlines(keepends=True),updated[f].splitlines(keepends=True),fromfile='a/'+f,tofile='b/'+f)) for f in original)
Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/replacement-intent-schema-wire.partial.patch").write_text(patch)
