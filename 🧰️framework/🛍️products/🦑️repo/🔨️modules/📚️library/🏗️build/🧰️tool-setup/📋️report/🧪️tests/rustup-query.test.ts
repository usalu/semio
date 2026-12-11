import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import rows from "./rustup-query.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};

test("only pinned non-installing Rustup version queries avoid admission",()=>{
 const rule=schema.definitions.NativeVersion.const.runtimeProbe.rustup,db=new Database(":memory:");
 try{expect(rule.environment.RUSTUP_AUTO_INSTALL).toBe("0");expect(rule.probeTimeoutMilliseconds).toBeGreaterThan(0);for(const row of rows){const expected=db.query("select ?='none' and ((?='rust' and ?='show,active-toolchain') or (?='rustup' and ?='--version')) ok").get(row.mode,row.id,row.arguments.join(","),row.id,row.arguments.join(",")) as {ok:number};const selected=(rule.readOnly as Record<string,readonly string[]>)[row.id];expect(row.mode==="none"&&JSON.stringify(selected)===JSON.stringify(row.arguments)).toBe(Boolean(expected.ok));expect(Boolean(expected.ok)).toBe(row.allowed);}}finally{db.close();}
 const source=readFileSync(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/✅️verify/🦀️.rs"),"utf8");expect(source).toContain("probe.read_only_verification(entry, &arguments)");expect(source).toContain("native_probe::observe(&plan.probe, command");
});
