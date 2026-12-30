/** 🔎 Applies exact IFC GlobalId lookup to the authenticated shadow sources. */
import assert from "node:assert/strict";

function replace(source: string, before: string, after: string): string {
  assert.equal(source.split(before).length, 2, before);
  return source.replace(before, after);
}

export function globalIdApp(source: string): string {
  source = replace(source, 'Find entity by ID, type or name', 'Find entity by STEP ID, GlobalId, type or name');
  source = replace(source, 'Objekt nach ID, Typ oder Name suchen', 'Objekt nach STEP-ID, GlobalId, Typ oder Name suchen');
  source = replace(source, 'type EntitySlot = { id: bigint; typeName: string;', 'type EntitySlot = { id: bigint; globalId?: string; typeName: string;');
  source = replace(source, '  const query = search.value.trim().normalize("NFC").toLocaleLowerCase(language);', '  const rawQuery = search.value.trim();\n  const query = rawQuery.normalize("NFC").toLocaleLowerCase(language);\n  const globalId = /^[0-3][0-9A-Za-z_$]{21}$/u.test(rawQuery);');
  source = replace(source, '  } else if (/^#?[0-9]+$/u.test(query)) {', '  } else if (globalId) {\n    searchPending = true;\n    updateControls();\n    const results: string[] = [];\n    let completed = 0;\n    for (const id of current.entityOrder) {\n      if (current.entities.get(id)?.globalId === rawQuery) results.push(id);\n      if (++completed % 1024 !== 0) continue;\n      searchResult.textContent = labels[language].searching + " · " + completed + " / " + current.entityOrder.length;\n      await hostContinuations.yieldContinuation();\n      if (generation !== searchGeneration || current !== model) return;\n    }\n    matched = results;\n  } else if (/^#?[0-9]+$/u.test(query)) {');
  source = replace(source, '    const attributes = ifcAttributeDeclarations(item.name) ?? [];\n    for (let index', '    const attributes = ifcAttributeDeclarations(item.name) ?? [];\n    const guidIndex = attributes.findIndex(attribute => attribute.name.toUpperCase() === "GLOBALID" && !attribute.derived);\n    const guid = item.args[guidIndex];\n    const globalId = guid?.kind === "string" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(guid.value) ? guid.value : undefined;\n    for (let index');
  source = replace(source, 'entities.set(id, { id: item.id, typeName: item.name, fields, typeProduct });', 'entities.set(id, { id: item.id, globalId, typeName: item.name, fields, typeProduct });');
  source = replace(source, 'entities.set(key, { id: row.id, typeName: row.typeName, typeProduct: false,', 'entities.set(key, { id: row.id, globalId: row.globalId, typeName: row.typeName, typeProduct: false,');
  return source;
}

export function globalIdEdition(source: string): string {
  return replace(source, 'export type EditionEntity = { id: bigint;', 'export type EditionEntity = { id: bigint; globalId?: string;');
}

export function globalIdWorker(source: string): string {
  for (const [attrs, args, kind] of [['ifc4AttributeDeclarations', 'entity.args', 'string'], ['ifc2x3AttributeDeclarations', 'entity.arguments', 'str']] as const) {
    const before = '        const attributes = ' + attrs + '(' + (kind === 'string' ? 'entity.name' : 'entity.typeName') + ') ?? [];\n        const index';
    const after = '        const attributes = ' + attrs + '(' + (kind === 'string' ? 'entity.name' : 'entity.typeName') + ') ?? [];\n        const guidIndex = attributes.findIndex(attribute => attribute.name.toUpperCase() === "GLOBALID" && !attribute.derived);\n        const guid = ' + args + '[guidIndex];\n        const globalId = ' + (kind === "string" ? "!entity.complex?.length && " : "") + 'guid?.kind === "' + kind + '" && /^[0-3][0-9A-Za-z_$]{21}$/u.test(guid.value) ? guid.value : undefined;\n        const index';
    source = replace(source, before, after);
  }
  source = replace(source, '          id: entity.id, typeName: entity.name, name:', '          id: entity.id, globalId, typeName: entity.name, name:');
  source = replace(source, '          id: instance.id, typeName: entity.typeName, name:', '          id: instance.id, globalId, typeName: entity.typeName, name:');
  return source;
}
