import {createHash} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.$defs.NoSpaceObservation.const,patterns=policy.patterns.map(pattern=>new RegExp(pattern,"u")),patchfile=schema.$defs.PatchfileObservation.const,parsePattern=new RegExp(patchfile.parsePattern,"u"),applyPattern=new RegExp(patchfile.applyPattern,"u");

/** 🩺️ Retains terminal identity and reports only allowlisted installer observations: the resource shortage and the rejected patchfile (reason key, error name and staged patch name), else the bare exit status.
 * @see ./🧪️tests/🟦️.ts */
export function repositoryDependencyInstallerFailureV1(message:string,scope:string,terminal:Readonly<{status:number|null;signal:string|null;stdout:string;stderr:string}>):Error{
 const failed=terminal.status!==null&&terminal.status!==0&&terminal.signal===null,lines=terminal.stderr.split(/\r?\n/u),space=failed&&lines.some(line=>patterns.some(pattern=>pattern.test(line))),parsed=failed?lines.map(line=>parsePattern.exec(line)?.[1]).find(name=>name!==undefined):undefined,applied=failed&&parsed!==undefined?lines.map(line=>applyPattern.exec(line)?.[1]).find(name=>name!==undefined):undefined,
 reason=space?policy.reason:parsed!==undefined?patchfile.reason:undefined,
 cause=Object.freeze({version:1,scope,status:terminal.status,signal:terminal.signal,stdoutSha256:createHash("sha256").update(terminal.stdout).digest("hex"),stderrSha256:createHash("sha256").update(terminal.stderr).digest("hex"),...(reason===undefined?{}:{reason}),...(parsed===undefined?{}:{detail:parsed}),...(applied===undefined?{}:{patch:applied})}),
 shown=space?policy.message:parsed!==undefined?patchfile.message+" ("+parsed+(applied===undefined?"":", "+applied)+")":terminal.signal!==null?"signal "+terminal.signal:"exit "+String(terminal.status);
 return Error(message+": "+shown,{cause});
}
