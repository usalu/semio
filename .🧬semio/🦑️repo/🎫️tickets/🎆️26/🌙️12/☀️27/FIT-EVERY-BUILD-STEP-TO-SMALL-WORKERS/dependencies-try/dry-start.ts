import {homedir} from "node:os";
import {join,sep} from "node:path";
const live="/Users/ueli/Documents/semio",library=live+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",processes=live+"/🧰️framework/🔨️modules/🏃️process";
const {repositoryPartitionBaseDirectoryV1,repositoryCacheControlDirectoryV1}=await import(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts"),{repositoryShortRootV1}=await import(library+"/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🏠️short-root.ts"),{leaseRegistryRootV1}=await import(processes+"/🔒️leases/🧭️order/🗂️registry/🟦️.ts");
const folder=join(homedir(),".local/share/semio/dependencies-try"),mount=join(folder,"m"),root=join(mount,"r000000"),environment={...process.env,SEMIO_LEASE_REGISTRY_DIRECTORY:join(mount,"registry")};
const rows:[string,string][]=[["repository",root],["dependencies partition",repositoryPartitionBaseDirectoryV1(root,"dependencies")],["store",join(repositoryPartitionBaseDirectoryV1(root,"dependencies"),"m")],["leases partition",repositoryPartitionBaseDirectoryV1(root,"leases")],["lease folder",join(repositoryPartitionBaseDirectoryV1(root,"leases"),"m","data")],["control",repositoryCacheControlDirectoryV1(root)],["lease registry",leaseRegistryRootV1(environment)],["short root (compiler parent, never opened)",repositoryShortRootV1(root,environment)]];
let outside=0;
for(const[name,path]of rows){const own=path===mount||path.startsWith(mount+sep),hub=path===live||path.startsWith(live+sep);if(hub||!own&&!name.startsWith("short root"))outside++;console.log((own?"mine   ":hub?"HUB    ":"outside")+"  "+name+": "+path);}
console.log("machine state declared: "+(process.env.SEMIO_MACHINE_STATE_DIRECTORY??"no"));
if(outside){console.log("STOP: "+outside+" path(s) not in the try folder");process.exit(1);}
