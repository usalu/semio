import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {trustedSourcingExtensionsV1,verifyTrustedBridgeReceiptsV1} from "./journey-trusted-extension.ts";
import fixture from "../../../../../../../✏️s/🔌️plugins/🪵️sourcing/🧪️tests/🧭️dev-route/🔣️.json" with {type:"json"};

test("trusted Sourcing extension claims match authored roster and parent",()=>{
 const configured=fixture.extensions,rows=configured.map(pluginId=>({pluginId,extendsPluginId:"sourcing",dependencies:["sourcing"]}));
 const db=new Database(":memory:");try{const oracle=db.query("select count(*) from json_each(?) where json_extract(value,'$.extendsPluginId')='sourcing' and json_extract(value,'$.dependencies[0]')='sourcing'").values(JSON.stringify(rows))[0] as [number];expect(oracle[0]).toBe(3);expect(trustedSourcingExtensionsV1(rows,configured)).toEqual(rows);expect(()=>trustedSourcingExtensionsV1(rows.slice(1),configured)).toThrow();expect(()=>trustedSourcingExtensionsV1([...rows,rows[0]!],configured)).toThrow();expect(()=>trustedSourcingExtensionsV1([{...rows[0]!,extendsPluginId:"other"},...rows.slice(1)],configured)).toThrow();expect(()=>trustedSourcingExtensionsV1([{...rows[0]!,dependencies:[]},...rows.slice(1)],configured)).toThrow();expect(()=>trustedSourcingExtensionsV1(rows,[configured[0]!,configured[0]!,configured[1]!])).toThrow();}finally{db.close();}
});

test("same-generation bridge evidence requires every matching browser response",async()=>{
 const expected=fixture.extensions.map((pluginId,index)=>({pluginId,bundleSha256:String(index).repeat(64),bridgeSha256:String(index+1).repeat(64),moduleUrl:`/store/generation/${index}/bridge.js`}));
 const observed=new Map(expected.map(row=>[row.pluginId,Promise.resolve(row.bridgeSha256)]));
 expect(await verifyTrustedBridgeReceiptsV1(expected,observed)).toEqual(expected);
 const missing=new Map(observed);missing.delete(expected[0]!.pluginId);await expect(verifyTrustedBridgeReceiptsV1(expected,missing)).rejects.toThrow();
 const forged=new Map(observed);forged.set(expected[1]!.pluginId,Promise.resolve("0".repeat(64)));await expect(verifyTrustedBridgeReceiptsV1(expected,forged)).rejects.toThrow();
});
