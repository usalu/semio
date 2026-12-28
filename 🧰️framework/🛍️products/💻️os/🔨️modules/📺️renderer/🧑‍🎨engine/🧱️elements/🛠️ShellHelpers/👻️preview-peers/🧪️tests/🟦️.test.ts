import {expect,test} from "vitest";
import {createElement,type PropsWithChildren} from "react";
import {renderHook} from "@testing-library/react";
import {createShellScope,ShellScopeProvider} from "@semio-tech/ui/elements/ShellScope";
import {createPreviewHosts,previewChannelV1,usePreviewChannel} from "../🟦️.ts";
import fixture from "./🔣️.json";

test("channels share one controller within a shell and isolate other shells",()=>{
 const a={},b={};expect(previewChannelV1(a,"one")).toBe(previewChannelV1(a,"one"));expect(previewChannelV1(a,"one")).not.toBe(previewChannelV1(b,"one"));expect(previewChannelV1(a,"one")).not.toBe(previewChannelV1(a,"two"));expect(previewChannelV1(null,"one")).toBe("one");
});

test("peer hit tests stay within a channel and old cleanup cannot remove a replacement",()=>{
 const hosts=createPreviewHosts(),old=hosts.register("a","left",()=>false),left=hosts.register("a","left",(x,y)=>x>=0&&x<100&&y>=0&&y<100),right=hosts.register("a","right",(x,y)=>x>=100&&x<200&&y>=0&&y<100);old();
 try{for(const row of fixture.cases)expect(hosts.containsPoint(row.channel,row.x,row.y),JSON.stringify(row)).toBe(row.expected);left();expect(hosts.containsPoint("a",10,5)).toBe(false);expect(hosts.containsPoint("a",110,5)).toBe(true);}finally{old();left();right();}
 expect(hosts.containsPoint("a",110,5)).toBe(false);
});

test("same callback in a replacement remains registered",()=>{
 const hosts=createPreviewHosts(),hit=()=>true,old=hosts.register("a","pane",hit),current=hosts.register("a","pane",hit);old();expect(hosts.containsPoint("a",0,0)).toBe(true);current();expect(hosts.containsPoint("a",0,0)).toBe(false);
});

test("the hook shares only the matching actual shell context",()=>{
 const a=createShellScope({shellId:"preview-a",initialLocale:"en"}),b=createShellScope({shellId:"preview-b",initialLocale:"en"});
 const wrap=(scope:typeof a)=>(props:PropsWithChildren)=>createElement(ShellScopeProvider,{scope},props.children);
 const first=renderHook(()=>usePreviewChannel("one"),{wrapper:wrap(a)}),peer=renderHook(()=>usePreviewChannel("one"),{wrapper:wrap(a)}),other=renderHook(()=>usePreviewChannel("one"),{wrapper:wrap(b)}),bare=renderHook(()=>usePreviewChannel("one"));
 try{expect(first.result.current).toBe(peer.result.current);expect(first.result.current).not.toBe(other.result.current);expect(bare.result.current).toBe("one");first.rerender();expect(first.result.current).toBe(peer.result.current);}finally{first.unmount();peer.unmount();other.unmount();bare.unmount();}
});
