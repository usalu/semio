import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { getByRole } from "@testing-library/dom";
import { JSDOM } from "jsdom";
import { documentsForShellV1, type ShellDocumentHostV1 } from "../🟦️.tsx";
import cases from "./cases.json" with { type: "json" };

test.each(cases)("$locale save indicator says $message", ({ locale, persisted, pending, following, failure, message, actions }) => {
  const library = documentsForShellV1({});
  library.documentLibraryViewV1.bind({ activeKey: () => "drawing" } as unknown as ShellDocumentHostV1);
  const view = renderToStaticMarkup(createElement(library.ShellDocumentSaveStateV1, {
    locale, following,
    status: { persisted, pendingMutations: pending, remote: { kind: "detached" }, ...(failure ? { writeFailure: { code: failure } } : {}) },
  }));
  const dom = new JSDOM(view);
  try {
    const indicator = getByRole(dom.window.document.body, "status"), sentence = indicator.querySelector("span")!;
    expect(sentence.textContent).toBe(message);
    expect([...indicator.querySelectorAll("button")].map((button) => button.textContent)).toEqual(actions);
    if (failure === "browser-quota") expect(sentence.title).toContain("storage is full");
  } finally { dom.window.close(); }
});

test("browser storage opens only with the document custody authority",async()=>{
 const {openBrowserStorageWithAuthorityV1}=await import("../🟦️.tsx"),rows=(await import("./storage-authority.json")).default;
 const Ajv=(await import("ajv")).default;expect(new Ajv().validate({type:"array",items:{type:"object",required:["hasLocks","opens"],additionalProperties:false,properties:{hasLocks:{type:"boolean"},opens:{type:"boolean"}}}},rows)).toBe(true);
 const {Database}=await import("bun:sqlite"),db=new Database(":memory:");
 try{db.run("CREATE TABLE cases (has_locks INTEGER, opens INTEGER)");for(const row of rows)db.run("INSERT INTO cases VALUES (?,?)",[Number(row.hasLocks),Number(row.opens)]);
 for(const row of rows){let opened=false;const locks=row.hasLocks?{request:async()=>{}} as unknown as Pick<LockManager,"request">:undefined;const task=openBrowserStorageWithAuthorityV1(locks,async()=>{opened=true;return "store";});
 if(row.opens)expect(await task).toBe("store");else await expect(task).rejects.toMatchObject({reason:"unavailable"});
 const oracle=db.query("SELECT opens FROM cases WHERE has_locks = ?").get(Number(row.hasLocks)) as {opens:number};expect(opened).toBe(Boolean(oracle.opens));}
 }finally{db.close();}
});

test("missing Web Locks starts the existing unsaved-browser UI",async()=>{
 const descriptor=Object.getOwnPropertyDescriptor(globalThis,"navigator"),previous=console.error;Object.defineProperty(globalThis,"navigator",{value:{},configurable:true});console.error=()=>{};
 try{const shell=documentsForShellV1({}),handle={createApp:async()=>17,loadAppDocumentArchive:async()=>{},readAppDocumentArchive:async()=>({})},app={id:"test",io:{artifactSchema:"drawing"}};
  const result=await shell.shellBrowserStartupV1(true,handle as never,app as never,[app as never],"en");expect(result?.instanceId).toBe(17);expect(shell.documentLibraryViewV1.snapshot().unstored).toBe(true);
 }finally{console.error=previous;if(descriptor)Object.defineProperty(globalThis,"navigator",descriptor);else Reflect.deleteProperty(globalThis,"navigator");}
});
