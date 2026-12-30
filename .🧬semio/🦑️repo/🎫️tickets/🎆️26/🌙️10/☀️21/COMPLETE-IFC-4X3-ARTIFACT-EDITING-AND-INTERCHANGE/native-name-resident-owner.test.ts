import { expect, test } from "bun:test";
import fixture from "./native-name-visible-cases.json";
import { NameResidentOwner } from "./native-name-resident-owner.ts";

test("only the resident publication can activate its fixed stage",()=>{
 const owner=new NameResidentOwner(), source={...fixture.publication}, live={...source};
 const first=owner.install(source); source.baseName="changed externally";
 const result=owner.activate(first,live); expect(result?.args.baseName).toBe(fixture.publication.baseName);
 expect(owner.activate({},live)).toBeUndefined();
 expect(owner.activate(first,{...live,revision:live.revision.slice(0,63)+"c"})).toBeUndefined();
 expect(owner.activate(first,{...live,selection:"wall-17"})).toBeUndefined();
 expect(owner.activate(first,{...live,instance:8})).toBeUndefined();
 expect(owner.activate(first,{...live,window:"other"})).toBeUndefined();
 const cancelled=new AbortController(); cancelled.abort(); expect(owner.activate(first,live,cancelled.signal)).toBeUndefined();
 const next=owner.install(fixture.publication); expect(owner.activate(first,live)).toBeUndefined();
 expect(owner.activate(next,live)).toBeDefined(); owner.retire(); expect(owner.activate(next,live)).toBeUndefined();
});
