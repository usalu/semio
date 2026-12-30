import { readFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { DatabaseSync } from "node:sqlite";
import { test } from "node:test";
import assert from "node:assert/strict";
import { releaseOwner } from "./offline-release-model.mjs";
const data = JSON.parse(await readFile(new URL("./offline-release.cases.json", import.meta.url)));
const schema = JSON.parse(await readFile(new URL("./offline-release.schema.json", import.meta.url)));
const Ajv = createRequire(import.meta.url)("ajv");
const validate = new Ajv({ allErrors: true }).compile(schema);
test("neutral fixture validates with AJV", () => assert.ok(validate(data), JSON.stringify(validate.errors)));
function oracle() {
  const db = new DatabaseSync(":memory:");
  db.exec("CREATE TABLE meta (candidate TEXT, current TEXT); INSERT INTO meta VALUES (NULL,NULL); CREATE TABLE assets (release TEXT, url TEXT, expected TEXT, actual TEXT, PRIMARY KEY(release,url)); CREATE TABLE pins (client TEXT PRIMARY KEY, release TEXT); CREATE TABLE admitted (release TEXT PRIMARY KEY)");
  const one = (sql, ...args) => db.prepare(sql).get(...args);
  const run = (sql, ...args) => db.prepare(sql).run(...args);
  const meta = () => one("SELECT * FROM meta");
  const intact = id => !!id && !!one("SELECT 1 FROM admitted WHERE release=?", id) && !one("SELECT 1 FROM assets WHERE release=? AND (actual IS NULL OR actual <> expected)", id);
  return {
    begin(id, assets) {
      if (meta().candidate || one("SELECT 1 FROM admitted WHERE release=?",id) || !id || !assets.length || new Set(assets.map(a=>a.url)).size !== assets.length) return false;
      run("UPDATE meta SET candidate=?",id); for (const a of assets) run("INSERT INTO assets VALUES (?,?,?,NULL)",id,a.url,a.digest); return true;
    },
    receive(url,digest) { return Number(run("UPDATE assets SET actual=? WHERE release=(SELECT candidate FROM meta) AND url=? AND actual IS NULL AND expected=?",digest,url,digest).changes) === 1; },
    commit() { const id=meta().candidate; if (!id || one("SELECT 1 FROM assets WHERE release=? AND (actual IS NULL OR actual <> expected)",id)) return false; run("INSERT INTO admitted VALUES (?)",id); run("UPDATE meta SET current=?, candidate=NULL",id); return true; },
    cancel() { const id=meta().candidate; if (!id) return false; run("DELETE FROM assets WHERE release=?",id); run("UPDATE meta SET candidate=NULL"); return true; },
    navigate(client,previous,update,safe) { const old=previous===null ? null : one("SELECT release FROM pins WHERE client=?",previous)?.release; if (previous!==null && !old || update && !safe) return false; const id=update ? meta().current : old ?? meta().current; if (!intact(id)) return false; run("INSERT OR REPLACE INTO pins VALUES (?,?)",client,id); return true; },
    asset(client,url) { const id=one("SELECT release FROM pins WHERE client=?",client)?.release; if(!intact(id))return null; const a=one("SELECT actual FROM assets WHERE release=? AND url=? AND actual=expected",id,url); return a ? `${id}:${a.actual}` : null; },
    restart() { return true; },
    close(client) { return Number(run("DELETE FROM pins WHERE client=?",client).changes)===1; },
    evict(id) { if(meta().current===id || one("SELECT 1 FROM pins WHERE release=?",id))return false; if(!one("SELECT 1 FROM admitted WHERE release=?",id))return false; run("DELETE FROM assets WHERE release=?",id); run("DELETE FROM admitted WHERE release=?",id); return true; },
    lose(id,url) { return Number(run("UPDATE assets SET actual=NULL WHERE release=? AND url=?",id,url).changes)===1; }
  };
}
for (const row of data.cases) test(row.name, () => {
  const model=releaseOwner(), sql=oracle(), document=Object.freeze({ id:"draft", revision:7, text:"unsaved" });
  for(const [index,step] of row.steps.entries()) {
    assert.deepEqual(model[step.op](...step.args),step.expect,`${index}: ${step.op} model`);
    assert.deepEqual(sql[step.op](...step.args),step.expect,`${index}: ${step.op} SQLite`);
    assert.deepEqual(document,{id:"draft",revision:7,text:"unsaved"});
  }
});
