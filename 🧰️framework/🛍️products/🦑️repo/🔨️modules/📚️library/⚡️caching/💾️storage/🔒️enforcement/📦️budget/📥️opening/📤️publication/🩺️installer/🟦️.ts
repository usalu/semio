import {createHash} from "node:crypto";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const policy=schema.$defs.NoSpaceObservation.const,patterns=policy.patterns.map(pattern=>new RegExp(pattern,"u"));

/** 🩺️ Retains terminal identity and reports only an allowlisted installer resource observation. */
export function repositoryDependencyInstallerFailureV1(message:string,scope:string,terminal:Readonly<{status:number|null;signal:string|null;stdout:string;stderr:string}>):Error{
 const reported=terminal.status!==null&&terminal.status!==0&&terminal.signal===null&&terminal.stderr.split(/\r?\n/u).some(line=>patterns.some(pattern=>pattern.test(line))),cause=Object.freeze({version:1,scope,status:terminal.status,signal:terminal.signal,stdoutSha256:createHash("sha256").update(terminal.stdout).digest("hex"),stderrSha256:createHash("sha256").update(terminal.stderr).digest("hex"),...(reported?{reason:policy.reason}:{})});
 return Error(message+(reported?": "+policy.message:""),{cause});
}
