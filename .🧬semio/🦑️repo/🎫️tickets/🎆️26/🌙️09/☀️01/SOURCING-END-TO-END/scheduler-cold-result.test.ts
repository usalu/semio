import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {prepareRepositoryCargoSchedulerV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🧰️native-helpers/🟦️.ts";

test("cold scheduler preparation returns the executable path",async()=>{
 const db=new Database(":memory:");try{const control={},store={environment:{SEMIO_BUILD_MODE:"release",CARGO_TARGET_DIR:"/target"},buildDirectory:"/build",toolchain:{digest:"tool"},storage:{},control,sourceBoundary:{}};
 const ports={requireIssuedResourceControlInvocationV1:()=>{},readBuildMode:()=>"release",schedulerCargoSelectionV1:()=>({manifest:"/cut/Cargo.toml",args:[]}),readNativeStorageReservationPolicyV1:()=>({leaseDirectory:"/leases"}),repositoryCargoNetworkV1:()=>({offline:true}),withRepositoryCargoInputsV1:async(_o:any,run:any)=>run({selections:[{arguments:[]}],environment:{},control}),schedulerSelectedManifestV1:()=>"/cut/Cargo.toml",requireSnapshotOnlyRootsV1:()=>{},schedulerSourceDigestV1:()=>"source",schedulerIdentityV1:()=>"id",schedulerAvailableDirectoriesV1:()=>({target:"/target",build:"/build"}),readSchedulerExecutablesV1:()=>undefined,withCompilerWorkspaceSharedWriteV1:async(_s:any,_l:any,_c:any,run:any)=>run(control),withCompilerCapacityConsumptionV1:async(_o:any,run:any)=>(await run({},control))(),shareSchedulerBuildV1:async()=>new Map([["semio-build-scheduler","/scheduler"]]),existsSync:()=>true};
 const actual=await prepareRepositoryCargoSchedulerV1({} as never,control as never,"/repo",store as never,"/cut",undefined,ports as never);const oracle=db.query("SELECT '/scheduler' AS path").get() as {path:string};expect(actual).toBe(oracle.path);
 }finally{db.close();}
});
