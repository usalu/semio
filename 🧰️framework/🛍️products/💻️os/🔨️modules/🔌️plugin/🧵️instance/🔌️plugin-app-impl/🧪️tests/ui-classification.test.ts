import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import fixture from "./ui-classification.json" with {type:"json"};

test("receiving action uses production classification validation",()=>{
 const caller=readFileSync(new URL("../🦀️.rs",import.meta.url),"utf8"),owner=readFileSync(new URL("../../../🪟️window-kits/🦀️.rs",import.meta.url),"utf8"),lines=caller.split(/\r?\n/),index=lines.findIndex(line=>line.trim()==="use semio_plugin_window_kits::validate_ui_dispatch_classification;");expect(index).toBeGreaterThan(0);expect(lines[index-1]!.trim()).not.toMatch(/^#\[cfg/);const start=caller.indexOf("async fn handle_response_action("),end=caller.indexOf("let kind = definition.kind;",start),body=caller.slice(start,end);expect(body).toContain("validate_ui_dispatch_classification(\"receiving app\", action, definition.semantics.execution.interactive_job)?");const begin=owner.indexOf("pub fn validate_ui_dispatch_classification("),finish=owner.indexOf("impl AppActionRegistry",begin),validator=owner.slice(begin,finish);expect(validator).toContain("classification == semio_framework::InteractiveJobClassification::Migrated");expect(validator).toContain("interactive-job.not-ui-safe");expect(new Ajv().validate({type:"object",required:["version","cases"],properties:{version:{const:1},cases:{type:"array",minItems:3}},additionalProperties:false},fixture)).toBe(true);const db=new Database(":memory:");try{for(const row of fixture.cases)expect(Boolean(db.query("select ? = ?").values(row.classification,"Migrated")[0]![0])).toBe(row.accepted);}finally{db.close();}
});
