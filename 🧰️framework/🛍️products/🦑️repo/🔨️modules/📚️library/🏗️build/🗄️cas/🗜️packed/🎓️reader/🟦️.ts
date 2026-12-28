/** 🎓️ What the installed native binary can read: a writer of the host store uses a form only when the generation that would collect the store declares it. The binary that reads a form writes the declaration into its own generation folder, so no flag has to be remembered and an older generation, having none, gets plain objects.
 * @see ../../🪦️reclaim/🦀️.rs
 * @see ./🧪️tests/🟦️.ts */
import {readFileSync} from "node:fs";
import {homedir} from "node:os";
import {join} from "node:path";
import layout from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🧬️schema/📍️install-layout.json" with {type:"json"};

const GENERATION=/^[0-9a-f]{64}$/u;

/** ⚖️ Whether the current installed generation declares that it reads packed objects; a missing or unreadable record answers no. `SEMIO_REPO_INSTALL_HOME` names another home of the installation (tests). */
export function casReaderReadsPackedV1(environment:Readonly<Record<string,string|undefined>>=process.env,platform:NodeJS.Platform=process.platform):boolean{
 try{
  const home=environment.SEMIO_REPO_INSTALL_HOME??homedir(),root=platform==="win32"?join(environment.LOCALAPPDATA??join(home,"AppData","Local"),...layout.windowsDirectory):join(home,...layout.unixReceiptDirectory);
  const generation=(JSON.parse(readFileSync(join(root,"current.json"),"utf8")) as {generation?:unknown}).generation;
  if(typeof generation!=="string"||!GENERATION.test(generation))return false;
  const declared=JSON.parse(readFileSync(join(root,"g",generation,"store-formats.json"),"utf8")) as {version?:unknown;formats?:unknown};
  return declared.version===1&&Array.isArray(declared.formats)&&declared.formats.includes("packed");
 }catch{return false;}
}
