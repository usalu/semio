/** 🏠️ Services are registered only for the account's own home. launchd, the systemd user manager and the Windows task scheduler are one per user and know nothing of a redirected `HOME`: a test with a scratch home once put its definition in the place of the real mesh of the machine, which was gone for 14 hours (28 December 2026).
 * @see ./🧪️tests/🔣️.json @see https://keith.github.io/xcode-man-pages/launchctl.1.html @see https://www.freedesktop.org/software/systemd/man/latest/systemctl.html */
import {spawnSync} from "node:child_process";
import {existsSync,realpathSync} from "node:fs";
import {tmpdir,userInfo} from "node:os";
import {delimiter,isAbsolute,join,sep} from "node:path";

const CHANGING={
 launchctl:/^(?:bootstrap|bootout|load|unload|kickstart|enable|disable|remove|submit|start|stop|kill)$/u,
 systemctl:/^(?:enable|disable|start|stop|restart|try-restart|reload|reload-or-restart|daemon-reload|daemon-reexec|link|mask|unmask|edit|revert|kill|reset-failed)$/u,
 loginctl:/^(?:enable-linger|disable-linger)$/u,
 schtasks:/^\/(?:create|delete|change|run|end)$/iu
};
const physical=path=>{try{return realpathSync(path);}catch{return path;}},below=(folder,path)=>path===folder||path.startsWith(folder+sep);
let known;

/** 🪪️ The home folder the account database names for this process, whatever `HOME` says; under Bun `os.homedir()` and `os.userInfo().homedir` both follow `HOME`, so macOS and Linux are asked. `undefined` when nobody answers, which is asked again the next time. On Windows it is what the runtime says. */
export function accountHomeV1(platform=process.platform){
 if(known!==undefined)return known;
 const ask={darwin:["/usr/bin/id",["-P"],8],linux:["getent",["passwd",String(process.getuid?.())],5]}[platform];
 const found=ask===undefined?userInfo().homedir:String(spawnSync(ask[0],ask[1],{encoding:"utf8",timeout:5000,windowsHide:true}).stdout??"").trim().split(":")[ask[2]];
 return found&&isAbsolute(found)?known=found:undefined;
}

/** 🔎️ Whether a command registers, removes, starts or stops a service; reading one does not. */
export const changesServiceV1=(command,args)=>{const rule=CHANGING[command.split(/[\\/]/u).at(-1).toLowerCase().replace(/\.exe$/u,"")];return rule!==undefined&&args.some(word=>rule.test(word));};

/** 🛑️ Why a command may not run: it changes a service while `home` (or another folder the service would live in, with the account's own one as `account`) is not the account's, in English and German; `undefined` when it may. A program below the temporary folder is a test's stand-in and may, unless `temporary` is `null`: who writes a definition as well asks that way, since the real service manager reads the file later. When nobody can name the account, a change is refused as well. */
export function foreignServiceRefusalV1(command,args,home,ports={}){
 if(!changesServiceV1(command,args))return undefined;
 const {temporary=tmpdir(),path=process.env.PATH??""}=ports,account="account" in ports?ports.account:accountHomeV1();
 if(account!==undefined&&physical(home)===physical(account))return undefined;
 const program=isAbsolute(command)?command:path.split(delimiter).map(folder=>join(folder,command)).find(file=>existsSync(file));
 if(temporary!==null&&program!==undefined&&below(physical(temporary),physical(program)))return undefined;
 const line=[command,...args].join(" ").slice(0,200);
 if(account===undefined)return `Refused: ${line}: the home of this account could not be asked, and a service is registered only for it. / Abgelehnt: ${line}: Das Home dieses Kontos ließ sich nicht erfragen, und ein Dienst wird nur dafür eingerichtet.`;
 return `Refused: ${line}: the services of this account belong to ${account}, but this process works with ${home}. / Abgelehnt: ${line}: Die Dienste dieses Kontos gehören zu ${account}, dieser Prozess arbeitet aber mit ${home}.`;
}
