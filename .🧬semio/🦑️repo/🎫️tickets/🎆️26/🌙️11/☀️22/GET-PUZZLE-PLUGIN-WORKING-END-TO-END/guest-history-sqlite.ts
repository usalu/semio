/** 🧮️ Replays the one authored creation and its history transitions with SQLite. */
import assert from "node:assert/strict";
import { DatabaseSync } from "node:sqlite";

export function replayCreatedEntity(mirror: string, edit: string, verb: "create-node" | "create-object" | "create-part", id: string): { id: string; kind: string } | null {
  const lines = mirror.split("\n");
  const editIndex = lines.findIndex(line => line.startsWith(`edit ${edit} `));
  assert(editIndex >= 0, "created edit in journal");
  const creation = lines[editIndex + 1]?.trim();
  assert(creation?.startsWith(`${verb} `), "expected typed creation");
  const parsedId = /\bid=([^ }]+)/u.exec(creation)?.[1];
  const kind = /\b(?:node-kind|object-kind|part-kind)=(?:"([^"]+)"|([^ }]+))/u.exec(creation);
  assert.equal(parsedId, id);
  assert(kind, "typed kind in creation");
  const database = new DatabaseSync(":memory:");
  try {
    database.exec("create table events (ordinal integer primary key, edit text not null, action text not null, entity text, kind text)");
    const insert = database.prepare("insert into events values (?, ?, ?, ?, ?)");
    insert.run(editIndex, edit, "create", id, kind[1] ?? kind[2]);
    for (const [ordinal, line] of lines.entries()) {
      const match = /^(revert|reinstate) \S+ .* operations=\[ ([^\]]+) \]/u.exec(line);
      if (match && match[2]!.trim().split(/\s+/u).includes(edit)) insert.run(ordinal, edit, match[1]!, null, null);
    }
    const row = database.prepare("select entity as id, kind from events where edit = ? and action = 'create' and coalesce((select action from events where edit = ? and action in ('revert','reinstate') order by ordinal desc limit 1),'reinstate') = 'reinstate'").get(edit, edit) as { id: string; kind: string } | undefined;
    return row ? { id: row.id, kind: row.kind } : null;
  } finally { database.close(); }
}

/** 🌐 Replays the persisted object origin and its one selection drag with SQLite. */
export function replayTranslatedObject(mirror: string, createdEdit: string, translatedEdit: string, id: string) {
  const lines = mirror.split("\n");
  const created = lines.findIndex(line => line.startsWith(`edit ${createdEdit} `));
  const translated = lines.findIndex(line => line.startsWith(`edit ${translatedEdit} `));
  assert(created >= 0 && translated > created, "ordered object creation and translation in journal");
  const creation = lines[created + 1]?.trim();
  const translation = lines[translated + 1]?.trim();
  assert(creation?.startsWith("create-object ") && /\bid=([^ }]+)/u.exec(creation)?.[1] === id);
  const origin = /\borigin=@([^ }]+)/u.exec(creation)?.[1];
  const drag = /^drag-selection offset=([^ ]+) targets=\[ ([^ ]+) \]$/u.exec(translation ?? "");
  assert(origin && drag?.[2] === id, "typed origin, drag vector and exact target");
  const triple = (value: string) => {
    const fields = value.split(",");
    const xyz = fields.map(Number);
    assert(fields.length === 3 && fields.every(Boolean) && xyz.every(Number.isFinite));
    return xyz;
  };
  const before = triple(origin);
  const offset = triple(drag[1]!);
  const database = new DatabaseSync(":memory:");
  try {
    database.exec("create table objects (id text primary key, x real, y real, z real)");
    database.prepare("insert into objects values (?, ?, ?, ?)").run(id, ...before);
    const row = database.prepare("update objects set x=x+?, y=y+?, z=z+? where id=? returning x,y,z")
      .get(...offset, id) as { x: number; y: number; z: number };
    return { before, offset, after: [row.x, row.y, row.z] };
  } finally { database.close(); }
}
