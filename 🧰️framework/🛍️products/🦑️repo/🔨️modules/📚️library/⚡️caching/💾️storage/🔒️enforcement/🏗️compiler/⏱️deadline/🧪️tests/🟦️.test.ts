import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import schema from "../🧬️schema/🔣️.json";
import rows from "./🔣️.json";
import {repositoryCompilerDeadlinePolicyV1} from "../🟦️.ts";
import {createProgressDeadlineV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/⏱️budget/🟦️.ts";

test("original production deadline has finite maximum and retains idle expiry",()=>{const valid=new Ajv({strict:true}).compile(schema),db=new Database(":memory:");for(const row of rows){expect(valid(row)).toBe(true);expect(db.query("SELECT CASE WHEN ? = 'production' AND ? = 'release' THEN 86400000 WHEN ? = 'production' THEN ? ELSE 21600000 END AS maximum").get(row.scope,row.mode,row.scope,row.originalMaximum)).toEqual({maximum:row.expectedMaximum});const policy=repositoryCompilerDeadlinePolicyV1(row.scope as "preparation"|"production",row.originalMaximum,{},row.mode as "prototype"|"release");expect(policy.maximumMilliseconds).toBe(row.expectedMaximum);expect(db.query("SELECT min(?, ?) AS maximum").get(policy.maximumMilliseconds,row.ancestorMaximum)).toEqual({maximum:row.effectiveMaximum});let now=0,idle=0;const deadline=createProgressDeadlineV1(policy,{now:()=>now,idle:()=>idle});now=policy.maximumMilliseconds-1;expect(deadline.expiry()).toBe(null);now++;expect(deadline.expiry()).toBe("maximum");now=policy.idleMilliseconds;idle=now;expect(deadline.expiry()).toBe("idle");}db.close();});

test("only actual artifact producer selects Original production scope",async()=>{const owner=await Bun.file(new URL("../../🟦️.ts",import.meta.url)).text(),native=await Bun.file(new URL("../../../../../📦️artifacts/🏗️native-build/🟦️.ts",import.meta.url)).text();expect(owner).toContain("readNativeCallerAuthorityV1(original.capabilities)");expect(owner).toContain("authority.child.maximumElapsedMilliseconds");expect(owner).toContain("productionScope&&!producer");expect(native).toContain('purpose==="produce"&&!options.commandPort?"production":undefined');});
