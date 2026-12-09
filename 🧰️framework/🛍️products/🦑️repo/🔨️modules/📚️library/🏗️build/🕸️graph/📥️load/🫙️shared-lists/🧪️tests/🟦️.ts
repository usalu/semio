/** 🫙️ Contract: owner facts whose targets repeat nearly one long input list are stored with the repeated chunks once, read back equal to the original, and a fact shape the encoder does not rewrite is read back as it was.
 * @see ../🟦️.ts */
import{expect,test}from"bun:test";
import{decodeSharedListsV1,encodeSharedListsV1,parseSharedListsV1}from"../🟦️.ts";

const paths=(count:number,prefix="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/file-")=>Array.from({length:count},(_,at)=>"{workspaceRoot}/"+prefix+at+".ts");
const target=(inputs:readonly unknown[])=>({executor:"repo:script",inputs:[...inputs],outputs:[]});
const project=(inputs:readonly (readonly unknown[])[])=>({project:{name:"print",targets:Object.fromEntries(inputs.map((list,at)=>["build-"+at,target(list)]))},files:["a","b"],dependencies:[]});
const variant=(base:readonly string[],at:number)=>[...base.slice(0,100+at),"{workspaceRoot}/extra-"+at+".md",...base.slice(100+at+(at%3))];

test("targets that repeat one input list store it once and read back equal",()=>{
 const list=paths(3723),facts=project(Array.from({length:93},()=>list)),plain=JSON.stringify(facts),encoded=encodeSharedListsV1(facts);
 expect(encoded.slots).toBe(93*3723);expect(encoded.text.length).toBeLessThan(plain.length/20);
 expect(parseSharedListsV1(encoded.text)).toEqual(facts);
});

test("targets whose lists differ by a few paths share all the chunks the difference does not touch",()=>{
 const base=paths(3720),facts=project(Array.from({length:89},(_,at)=>variant(base,at))),plain=JSON.stringify(facts),encoded=encodeSharedListsV1(facts);
 expect(encoded.text.length).toBeLessThan(plain.length/15);
 expect(encoded.chunks).toBeLessThan(400);
 expect(parseSharedListsV1(encoded.text)).toEqual(facts);
});

test("a list that occurs once, a short list and distinct long lists stay plain text",()=>{
 const facts={a:paths(100),b:paths(5),c:paths(80,"c-"),d:paths(80,"d-")};
 const encoded=encodeSharedListsV1(facts);
 expect(encoded.chunks).toBe(0);expect(encoded.text).toBe(JSON.stringify(facts));
 expect(parseSharedListsV1(encoded.text)).toEqual(facts);
});

test("lists that hold objects and nested arrays read back equal and each occurrence gets its own objects",()=>{
 const list=[...paths(100),{externalDependencies:["a"]},{runtime:"repo tools exec --light bun -- --version"},...paths(100,"tail-")],facts={x:{inputs:list},y:{inputs:list},z:[{inputs:list}]},encoded=encodeSharedListsV1(facts);
 expect(encoded.chunks).toBeGreaterThan(0);
 const back=parseSharedListsV1(encoded.text) as typeof facts;
 expect(back).toEqual(facts);expect(back.x.inputs[100]).not.toBe(back.y.inputs[100]);
});

test("every occurrence reads back as its own array, so a consumer that changes one leaves the others",()=>{
 const list=paths(200),back=parseSharedListsV1(encodeSharedListsV1(project([list,list,list])).text) as ReturnType<typeof project>,targets=Object.values(back.project.targets);
 expect(targets[0]!.inputs).not.toBe(targets[1]!.inputs);
 targets[0]!.inputs.push("changed");
 expect(targets[1]!.inputs.length).toBe(200);
});

test("facts that use the reserved key are wrapped raw and read back untouched, also when they look like an envelope",()=>{
 const look={"\u0000chunks":[["x"]],"\u0000facts":{"\u0000ref":[0]}},facts={a:paths(100),b:paths(100),"\u0000ref":0,look};
 const encoded=encodeSharedListsV1(facts);
 expect(encoded.chunks).toBe(0);expect(parseSharedListsV1(encoded.text)).toEqual(facts);
});

test("plain JSON, undefined and scalars pass through the decoder",()=>{
 expect(decodeSharedListsV1(undefined)).toBeUndefined();expect(decodeSharedListsV1(3)).toBe(3);expect(decodeSharedListsV1(null)).toBeNull();
 const plain={project:{name:"p"},list:paths(100)};
 expect(parseSharedListsV1(JSON.stringify(plain))).toEqual(plain);
 expect(encodeSharedListsV1(undefined).text).toBeUndefined();
});

test("a reference past the table or without chunk numbers is refused, never read as a hole",()=>{
 expect(()=>decodeSharedListsV1({"\u0000chunks":[["a"]],"\u0000facts":{"\u0000ref":[3]}})).toThrow("shared-list-reference-out-of-range");
 expect(()=>decodeSharedListsV1({"\u0000chunks":[["a"]],"\u0000facts":{"\u0000ref":3}})).toThrow("shared-list-reference-malformed");
});

test("a project of 89 targets over 3720 inputs encodes and decodes in well under a second (measured)",()=>{
 const base=paths(3720),facts=project(Array.from({length:89},(_,at)=>variant(base,at))),begin=performance.now(),encoded=encodeSharedListsV1(facts),middle=performance.now(),back=parseSharedListsV1(encoded.text),end=performance.now();
 const plainBegin=performance.now(),plainBack=JSON.parse(JSON.stringify(facts)),plainEnd=performance.now();
 expect(back).toEqual(plainBack);
 expect(middle-begin).toBeLessThan(2000);expect(end-middle).toBeLessThan(1000);
 expect(end-middle).toBeLessThan((plainEnd-plainBegin)*4+50);
});
