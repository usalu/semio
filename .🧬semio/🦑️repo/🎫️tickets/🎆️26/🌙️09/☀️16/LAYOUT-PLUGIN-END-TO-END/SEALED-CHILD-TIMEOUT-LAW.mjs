import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
import {DatabaseSync} from "node:sqlite";
const {cases}=JSON.parse(readFileSync(new URL("./SEALED-CHILD-TIMEOUT-LAW.json",import.meta.url),"utf8"));const db=new DatabaseSync(":memory:");
try {db.exec("CREATE TABLE events(seq INTEGER,name TEXT)");for(const row of cases){db.exec("DELETE FROM events");row.events.forEach((value,i)=>db.prepare("INSERT INTO events VALUES(?,?)").run(i,value));const found=db.prepare("SELECT EXISTS(SELECT 1 FROM events WHERE name=?) AS yes");const closed=found.get("close").yes===1,expected=closed?(found.get("timeout").yes?"timeout":found.get("cancel").yes?"cancel":"close"):"pending";assert.equal(expected,row.terminal,row.id);assert.equal(closed,row.release,row.id);}}finally{db.close()}
console.log("SQLite timeout custody vectors verified");
