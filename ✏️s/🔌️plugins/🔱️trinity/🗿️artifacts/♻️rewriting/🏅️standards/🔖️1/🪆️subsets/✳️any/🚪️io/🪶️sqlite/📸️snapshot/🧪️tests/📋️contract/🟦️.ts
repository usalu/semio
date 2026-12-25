/** ♻️ Handwritten Rewriting SQL interpreted independently before provider opt-in. */
import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import corpus from "../🧫️fixtures/🔣️.json";
import sql from "../../🗄️.sql" with { type: "text" };

type PropertyCase = { variant: string; value?: boolean | string; elements?: readonly PropertyCase[]; members?: readonly { key: string; value: PropertyCase }[] };
function scalar(hex: string): [number | null, bigint, string] {
  const word = BigInt("0x" + hex), view = new DataView(new ArrayBuffer(8));
  view.setBigUint64(0, word);
  const value = view.getFloat64(0);
  return [Number.isNaN(value) ? null : value, BigInt.asIntN(64, word), Number.isNaN(value) ? "nan" : value === Infinity ? "positiveInfinity" : value === -Infinity ? "negativeInfinity" : "finite"];
}
function independent(hex: string): Database {
  const db = new Database(":memory:", { safeIntegers: true });
  db.exec(sql);
  db.query("INSERT INTO rewriting_document VALUES(1,1)").run();
  const [value, bits, kind] = scalar(hex);
  for (const [index, layout] of corpus.nativeCase.ruleLayout.entries()) db.query("INSERT INTO rewriting_layout VALUES(?,1,?,?,?,?,?,?,?)").run(index + 1, layout.key, value, value, bits, kind, bits, kind);
  let nodes = 0, booleans = 0, numbers = 0, strings = 0, elements = 0, members = 0;
  function insert(v: PropertyCase): number {
    const id = ++nodes;
    db.query("INSERT INTO rewriting_value VALUES(?,?)").run(id, v.variant);
    switch (v.variant) {
      case "null": break;
      case "bool": db.query("INSERT INTO rewriting_boolean VALUES(?,?,?)").run(++booleans, id, v.value === true ? 1 : 0); break;
      case "number": db.query("INSERT INTO rewriting_number VALUES(?,?,?,?,?)").run(++numbers, id, value, bits, kind); break;
      case "string": db.query("INSERT INTO rewriting_string VALUES(?,?,?)").run(++strings, id, v.value as string); break;
      case "array": for (const [ordinal, child] of (v.elements ?? []).entries()) db.query("INSERT INTO rewriting_array_element VALUES(?,?,?,?)").run(++elements, id, ordinal, insert(child)); break;
      case "object": for (const [ordinal, member] of (v.members ?? []).entries()) db.query("INSERT INTO rewriting_object_member VALUES(?,?,?,?,?)").run(++members, id, ordinal, member.key, insert(member.value)); break;
      default: throw new Error("Neutral Rewriting variant");
    }
    return id;
  }
  for (const [index, binding] of corpus.nativeCase.parameterBindings.entries()) db.query("INSERT INTO rewriting_binding VALUES(?,1,?,?)").run(index + 1, binding.key, insert(binding.value));
  const document = corpus.nativeCase, rule = document.rule, strategy = rule.strategy;
  function property(v: any): PropertyCase {
    switch(v.kind){
      case "null":return {variant:"null"};
      case "bool":case "string":return {variant:v.kind,value:v.value};
      case "number":return {variant:"number"};
      case "array":return {variant:"array",elements:v.values.map(property)};
      case "object":return {variant:"object",members:Object.entries(v.values).sort(([a],[b])=>a<b?-1:a>b?1:0).map(([key,value])=>({key,value:property(value)}))};
      default:throw Error("Neutral rule property variant");
    }
  }
  db.query("INSERT INTO rewriting_rule VALUES(1,1,?,?,?,?,?,?,?,?)").run(rule.condition,strategy.mode,strategy.dangling,strategy.injective?1:0,strategy.limits.steps,strategy.limits.elements,strategy.limits.matches,strategy.times??null);
  for(const[ordinal,g]of (rule.groups as any[]??[]).entries())db.query("INSERT INTO rewriting_group VALUES(?,1,?,?,?)").run(ordinal+1,ordinal,g.name,g.condition??null);
  let ports = 0;
  for(const[ordinal,n]of (rule.nodes as any[]).entries()){db.query("INSERT INTO rewriting_node VALUES(?,1,?,?,?,?,?,?,?)").run(ordinal+1,ordinal,n.var,n.kind??null,n.role,n.group??null,n.ensure?1:0,n.newKind??null);for(const[slot,p]of n.ports.entries())db.query("INSERT INTO rewriting_port VALUES(?,?,?,?,?,?,?,?,?,?)").run(++ports,ordinal+1,slot,p.id,p.kind??null,p.direction??null,p.newKind??null,p.role??null,p.any===undefined?null:p.any?1:0,p.free===undefined?null:p.free?1:0);}
  for(const[ordinal,e]of (rule.edges as any[]).entries())db.query("INSERT INTO rewriting_edge VALUES(?,1,?,?,?,?,?,?,?,?,?,?,?,?)").run(ordinal+1,ordinal,e.var,e.kind??null,e.role,e.group??null,e.ensure?1:0,e.directed?1:0,e.source.node,e.source.port??null,e.target.node,e.target.port??null,e.newKind??null);
  for(const[ordinal,a]of rule.assignments.entries())db.query("INSERT INTO rewriting_assignment VALUES(?,1,?,?,?,?)").run(ordinal+1,ordinal,a.var,a.property,a.expression);
  for(const[ordinal,p]of rule.parameters.entries())db.query("INSERT INTO rewriting_parameter VALUES(?,1,?,?,?,?)").run(ordinal+1,ordinal,p.name,p.kind,insert(property(p.default)));
  const graph=document.workingGraph;
  db.query("INSERT INTO jack_document VALUES(1,?,?,?,?,?)").run(graph.schema,graph.name,graph.manifestId,null,graph.query);
  const camera=[graph.camera.x,graph.camera.y,graph.camera.zoom].map(v=>scalar(v.bits));
  db.query("INSERT INTO jack_camera VALUES(1,1,?,?,?,?,?,?,?,?,?)").run(...camera.map(v=>v[0]),...camera.flatMap(v=>[v[1],v[2]]));
  const child=graph.content;
  db.query("INSERT INTO jack_content_child VALUES(1,1,?,?,?,?,?)").run(child.childId,child.target.artifactId,child.target.dialect.artifactKind,child.target.dialect.standard,child.target.dialect.subset);
  return db;
}
test("Rewriting nineteen authored tables preserve every persisted domain relationship", () => {
  const db = independent(corpus.binary64Bits[0]!);
  try {
    expect(db.query("SELECT name FROM sqlite_schema WHERE type='table'").all().length).toBe(19);
    for (const [table, width] of Object.entries(corpus.tableWidths)) expect(db.query("PRAGMA table_info(" + table + ")").all().length).toBe(width);
    for (const [table, count] of Object.entries(corpus.tableRowCounts)) expect((db.query("SELECT count(*) AS n FROM " + table).get() as { n: bigint }).n).toBe(BigInt(count));
    expect(db.query("PRAGMA foreign_key_check").all()).toEqual([]);
    expect((db.query("SELECT DISTINCT variant FROM rewriting_value ORDER BY variant").all() as { variant: string }[]).map(v => v.variant)).toEqual([...corpus.propertyValueVariants].sort());
    expect(db.query("SELECT j.name,j.query,r.condition FROM rewriting_document d JOIN jack_document j ON j.id=d.working_graph_id JOIN rewriting_rule r ON r.document_id=d.id").get()).toEqual({name:corpus.nativeCase.workingGraph.name,query:corpus.nativeCase.workingGraph.query,condition:corpus.nativeCase.rule.condition});
    expect((db.query("SELECT map_key FROM rewriting_binding ORDER BY id").all() as { map_key: string }[]).map(v => v.map_key)).toEqual(corpus.nativeCase.parameterBindings.map(v => v.key));
    expect((db.query("SELECT value FROM rewriting_boolean ORDER BY id").all() as { value: bigint }[]).map(v => v.value)).toEqual([0n, 1n, 0n]);
  } finally { db.close(); }
});
for (const word of corpus.binary64Bits) test("Rewriting queryable exact scalar word " + word, () => {
  const db = independent(word);
  try {
    const [query, bits, kind] = scalar(word);
    for (const row of db.query("SELECT value,value_ieee754_bits,value_numeric_class FROM rewriting_number").all() as { value: number | null; value_ieee754_bits: bigint; value_numeric_class: string }[]) {
      expect(row.value).toBe(query === 0 ? 0 : query);
      expect(row.value_ieee754_bits).toBe(bits);
      expect(row.value_numeric_class).toBe(kind);
    }
    for (const row of db.query("SELECT x,y,x_ieee754_bits,y_ieee754_bits,x_numeric_class,y_numeric_class FROM rewriting_layout").all() as { x: number | null; y: number | null; x_ieee754_bits: bigint; y_ieee754_bits: bigint; x_numeric_class: string; y_numeric_class: string }[]) {
      expect(row.x).toBe(query === 0 ? 0 : query);
      expect(row.y).toBe(query === 0 ? 0 : query);
      expect(row.x_ieee754_bits).toBe(bits);
      expect(row.y_ieee754_bits).toBe(bits);
      expect(row.x_numeric_class).toBe(kind);
      expect(row.y_numeric_class).toBe(kind);
    }
    const published = Database.deserialize(db.serialize(), { safeIntegers: true });
    try { expect(published.query("PRAGMA integrity_check").get()).toEqual({ integrity_check: "ok" }); expect(published.query("PRAGMA foreign_key_check").all()).toEqual([]); }
    finally { published.close(); }
  } finally { db.close(); }
});
