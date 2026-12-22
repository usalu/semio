import {plugin} from "bun";
const replacements:Record<string,string>=JSON.parse(process.env.SEMIO_PROFILE_CANDIDATES!);
plugin({name:"ticket-profile-candidates",setup(build){
 build.onResolve({filter:/prototype-local\.json$/},args=>({path:args.path,namespace:"ticket-fixture"}));
 build.onLoad({filter:/.*/,namespace:"ticket-fixture"},()=>({contents:"export default "+process.env.SEMIO_PROFILE_FIXTURE!,loader:"js"}));
 for(const [path,contents] of Object.entries(replacements)){
  const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");
  build.onLoad({filter},()=>path.endsWith(".ts")?{contents,loader:"ts"}:{contents:"export default "+contents,loader:"js"});
 }
}});
