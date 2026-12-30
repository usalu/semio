/** ✋️ Reads, on this machine and now, what the holds answer to an automatic install, to an unattended one and to one by hand. Changes nothing. */
import {join} from "node:path";
const root=process.argv[2]!,{publicationHoldForRootV1,automaticInstallRefusedV1,installRefusedV1,INSTALL_BY_HAND_WORD_V1}=await import(join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/📤️publication/🟦️.ts"));
const quiet=()=>undefined,ask=(words:string[],environment:Record<string,string>)=>{try{return installRefusedV1(root,true,words,quiet,environment)?"refused quietly":"let through";}catch(error){return"refused with an error: "+(error as Error).message.slice(0,160);}};
console.log(JSON.stringify(publicationHoldForRootV1(root,true)));
console.log("background self-reinstall (heal):",automaticInstallRefusedV1(root,true,quiet,{SEMIO_REPO_INSTALL_SOURCE:"heal"}),ask([],{SEMIO_REPO_INSTALL_SOURCE:"heal"}));
console.log("a call without the word:",ask([],{}));
console.log("a person with the word:",ask([INSTALL_BY_HAND_WORD_V1],{}));
