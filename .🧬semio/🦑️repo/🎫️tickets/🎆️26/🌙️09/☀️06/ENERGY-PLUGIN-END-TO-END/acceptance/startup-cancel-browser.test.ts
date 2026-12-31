import {Database} from "bun:sqlite";
import {readdirSync} from "node:fs";
import {expect,test} from "bun:test";
import cases from "./startup-cancel-browser.fixture.json";
import {cancelSourceUnchanged} from "./startup-cancel-evidence.ts";
import {scenario} from "./startup-cancel-browser.ts";
test("the browser cancellation evidence matches independent SQLite checks",()=>{const db=new Database(":memory:");try{const q=db.query("SELECT (?1=2 AND ?2=2 AND ?3=?4 AND ?5=?6 AND ?7=1 AND ?8=1 AND ?9=?10 AND ?11=?12 AND ?12<>?6) AS ok");for(const {source:s,accepted} of cases){const r=q.get(s.beforeRevision,s.afterRevision,s.beforeSavedAt,s.afterSavedAt,JSON.stringify(s.beforeBytes),JSON.stringify(s.afterBytes),s.provenBeforeRevision,s.provenRevision,s.provenBeforeSavedAt,s.provenSavedAt,JSON.stringify(s.provenBeforeBytes),JSON.stringify(s.provenBytes)) as {ok:number};expect(Boolean(r.ok)).toBe(accepted);expect(cancelSourceUnchanged(s)).toBe(accepted)}}finally{db.close()}});
test("standalone renderer gate is excluded from Energy scenario discovery",()=>{expect(scenario.id).toBe("startup-cancel-browser");expect(typeof scenario.run).toBe("function");expect(readdirSync(new URL("./scenarios/",import.meta.url)).some(name=>name.includes("startup-cancel-browser"))).toBe(false)});

test("missing or malformed browser evidence never passes",()=>{expect(cancelSourceUnchanged(undefined)).toBe(false);expect(cancelSourceUnchanged({} as never)).toBe(false);const good=cases[0]!.source;expect(cancelSourceUnchanged({...good,beforeBytes:[]})).toBe(false);expect(cancelSourceUnchanged({...good,beforeSavedAt:NaN})).toBe(false)});
