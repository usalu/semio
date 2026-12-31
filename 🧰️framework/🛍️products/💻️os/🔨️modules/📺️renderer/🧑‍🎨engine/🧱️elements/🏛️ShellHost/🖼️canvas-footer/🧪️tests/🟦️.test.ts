import {readFileSync} from "node:fs";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import ts from "typescript";
import fixture from "./🔣️.json" with {type:"json"};
import schema from "./🧬️.json" with {type:"json"};

function productionFunction(relative:string,name:string):string{
 const path=new URL(relative,import.meta.url),file=ts.createSourceFile(path.pathname,readFileSync(path,"utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
 const declaration=file.statements.find((row):row is ts.FunctionDeclaration=>ts.isFunctionDeclaration(row)&&row.name?.text===name);
 if(!declaration)throw Error(`Missing actual ${name}`);
 return declaration.getText(file).replace(/^export\s+/u,"");
}

test("canvas footer mounts and routes the held shell context",()=>{
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const hook=productionFunction("../🟢️build-shell-context/🟦️.tsx","useBuildShellContext");
 const footer=productionFunction("../🟦️.tsx","useCanvasAndFooter");
 const events:string[]=[],selections:unknown[][]=[],commands:string[]=[],cleanups:(()=>void)[]=[];
 const root={addEventListener:(name:string)=>events.push(`add:${name}`),removeEventListener:(name:string)=>events.push(`remove:${name}`)};
 const scope={rootRef:{current:root}},windowMenu={actions:new Map([[fixture.window,[{id:fixture.action,label:"Edit",kind:"command"}]]]),select:(...args:unknown[])=>selections.push(args)};
 const state={session:{app:{controllerId:"shell",actions:[],commands:[],modes:[]}},activeWindowId:fixture.window,appLabelsOverlay:{},uiTerminology:"native",uiLocale:"en",keysByActionId:new Map(),hasOpenArtifactSurfaces:true,scope,dispatch:(command:{type:string})=>commands.push(command.type),setShellContextMenu:()=>{}};
 const ports={buildPluginFilterState:()=>state,useCanvas:()=>({canvas:null}),useFooterItemsState:()=>({footerItems:[],buildPanelProps:()=>{}}),useAgentShellPortV1:()=>{},useLaunchLink:()=>{},useCallback:(value:unknown)=>value,useEffect:(effect:()=>void|(()=>void))=>{const cleanup=effect();if(cleanup)cleanups.push(cleanup)},organizeContextMenu:(items:unknown[])=>items,formatKeybindingShortcut:(value:string)=>value,isContextMenuPointerTarget:()=>false,mapContextMenuSpecs:(items:{id:string;action?:string}[],run:(action:string,args?:unknown)=>void)=>items.filter(row=>row.action).map(row=>({id:row.id,invoke:()=>run(row.action!)})),actionCategoryId:()=>"edit",actionRequiresStagedForm:()=>false,openArtifactWithText:()=>"Open with",resolveAppLabel:(_:unknown,__:unknown,___:unknown,value:string)=>value,resolveManifestLabel:(value:string)=>value,shellLabel:()=>"Search",editorTargetWindowId:()=>fixture.window,FRAMEWORK_SETTINGS_PANEL_ID:"settings",FRAMEWORK_SETTINGS_DEFAULT_APPS_TAB_ID:"apps"};
 const compile=(body:string)=>{const source=ts.transpileModule(`${hook}\n${body}`,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,jsx:ts.JsxEmit.React}}).outputText;return new Function(...Object.keys(ports),`${source}\nreturn useCanvasAndFooter;`)(...Object.values(ports)) as (core:unknown)=>{buildShellContextMenuItems:()=>{id:string;invoke:()=>void}[]};};
 const broken=footer.replace(/windowMenu:\s*core\.windowMenu\s*,\s*scope\s*,\s*dispatch\s*,/u,"dispatchShellMenuAction: () => {},");
 expect(broken).not.toBe(footer);expect(()=>compile(broken)({windowMenu})).toThrow();
 const run=compile(footer);
 const output=run({windowMenu}),items=output.buildShellContextMenuItems();
 for(const id of [`shell-menu.action.${fixture.action}`,"shell.openPalette","shell.openArtifactWith"])items.find(item=>item.id===id)!.invoke();
 expect(selections).toEqual([[fixture.window,fixture.action,fixture.selectionSource,undefined]]);
 expect(commands).toEqual(fixture.shellActions);
 for(const cleanup of cleanups)cleanup();
 expect(events).toEqual([`add:${fixture.listener}`,`remove:${fixture.listener}`]);
 const db=new Database(":memory:");try{const oracle=db.query<{n:number},[string]>("select count(*) n from json_each(?)").get(JSON.stringify(fixture.shellActions))!;expect(commands.length).toBe(oracle.n);}finally{db.close();}
});
