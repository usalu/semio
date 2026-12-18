import {lstatSync,statfsSync} from "node:fs";
import {basename,dirname,join} from "node:path";
import {setTimeout as pause} from "node:timers/promises";
import {captureOwnedCommandV1} from "../../../../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts";
import {checkResourceLeaseControl} from "../../../../../../../../../../🔨️modules/🏃️process/🔒️leases/🟦️.ts";
import {observeDarwinHostCommitmentCapacityV1,requireDarwinHostCommitmentV1,type DarwinHostCommitmentV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️host/🧮️commitment/🟦️.ts";
import {createNativeDirectoryGrowFilesV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/📈️grow/🟦️.ts";
import {readNativeImageRetirementFileV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📄️retirement-file/🟦️.ts";
import {nativeImageHdiutilProgramV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🛠️hdiutil/🟦️.ts";
import {createNativeImageVolumeSilenceSeedV1,nativeImageSeededCreateArgumentsV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤫️silence/🟦️.ts";
import {nativeImageSparseGrowArgumentsV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts";
import {sampleRepositoryHostFloorV1} from "../../../📦️budget/🛡️floor/🟦️.ts";
import {inspectDarwinDetachedCompilerBackingV1} from "./📥️inspection/🟦️.ts";
import {DARWIN_RUST_SUBSTRATE_RECEIPT_V1} from "./🧾️receipt/🟦️.ts";
import type {DarwinFundedRustSubstrateBirthPortV1} from "./🟦️.ts";
import nativeSchema from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧬️schema/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

const limits=nativeSchema.definitions.ImageProtocol.const;
const protocol=schema.definitions.Protocol.const;
const same=(left:readonly string[],right:readonly string[])=>left.length===right.length&&left.every((value,index)=>value===right[index]);

function readStage(path:string):ReturnType<typeof readNativeImageRetirementFileV1>|undefined{
 return lstatSync(path,{throwIfNoEntry:false})===undefined?undefined:readNativeImageRetirementFileV1(path,DARWIN_RUST_SUBSTRATE_RECEIPT_V1.maximumReceiptBytes);
}

/** ⚖️ Whether the host ledger holds this stage's own charge: the charge of an image is its request cost, which never exceeds the image envelope, so the held total must cover the request cost and not the whole envelope. Pure. @see ./🧪️tests/funding.json */
export function darwinStageFundingHeldV1(input:Readonly<{heldBytes:number;commitmentBytes:number;maximumPhysicalBytes:number}>):boolean{return input.heldBytes>=input.commitmentBytes&&input.commitmentBytes<=input.maximumPhysicalBytes;}

/** 🌱️ Runs only the authored seeded create and grow inside the original mounted-child staging owner. */
export function createFundedDarwinCompilerBirthPortV1(proof:DarwinHostCommitmentV1,checkWriter:()=>void):DarwinFundedRustSubstrateBirthPortV1{
 return Object.freeze<DarwinFundedRustSubstrateBirthPortV1>({async withReservation(request,control,body){
  const check=()=>{checkResourceLeaseControl(control);checkWriter();requireDarwinHostCommitmentV1(proof,request.directory,request.maximumPhysicalBytes,control);};
  check();
  if(request.image!==join(request.directory,protocol.backing)||request.seed!==join(request.directory,protocol.seed)||
    request.receipt!==join(request.directory,DARWIN_RUST_SUBSTRATE_RECEIPT_V1.receipt)||basename(request.image)!==protocol.backing)throw Error("Exact funded Darwin stage paths required");
  const host=sampleRepositoryHostFloorV1(dirname(request.directory));
  if(!host)throw Error("Darwin compiler host floor could not be measured");
  const reserved=await observeDarwinHostCommitmentCapacityV1(proof,host.floorBytes,control);check();
  const files=createNativeDirectoryGrowFilesV1(),staging=request.receipt+".next";
  const funding=()=>{
   check();
   const fs=statfsSync(dirname(request.directory),{bigint:true});
   const free=fs.bavail*fs.bsize;
   if(free<0n||free>BigInt(Number.MAX_SAFE_INTEGER)||!darwinStageFundingHeldV1({heldBytes:reserved.heldBytes,commitmentBytes:request.commitmentBytes,maximumPhysicalBytes:request.maximumPhysicalBytes}))throw Error("Original bounded Darwin stage funding required");
   const hostFreeBytes=Number(free);
   return Object.freeze({hostFreeBytes,ceilingBytes:Math.max(0,hostFreeBytes-reserved.floorBytes),committedBytes:reserved.heldBytes-request.commitmentBytes});
  };
  return body({
   control,check,funding,
   readReceipt:async()=>{check();const record=readStage(request.receipt);check();return record&&JSON.parse(record.bytes.toString("utf8"));},
   async publish(previous,next){
    check();
    const held=readStage(request.receipt),observed=held&&JSON.parse(held.bytes.toString("utf8"));
    if(JSON.stringify(observed)!==JSON.stringify(previous))throw Error("Original funded Darwin stage receipt changed");
    const bytes=Buffer.from(JSON.stringify(next)+"\n");
    if(bytes.length>DARWIN_RUST_SUBSTRATE_RECEIPT_V1.maximumReceiptBytes)throw Error("Bounded funded Darwin stage receipt required");
    files.create(staging,bytes);
    const staged=readStage(staging),current=readStage(request.receipt);
    if(!staged?.bytes.equals(bytes)||current?.stamp!==held?.stamp)throw Error("Original Darwin stage publication changed");
    check();
    files.rename(staging,request.receipt);files.flush(request.directory);
    if(!readStage(request.receipt)?.bytes.equals(bytes))throw Error("Durable funded Darwin stage receipt required");
    check();
   },
   detachedBacking:()=>inspectDarwinDetachedCompilerBackingV1({...request,control,check}),
   async run(program,args,signal){
    check();
    if(program!==nativeImageHdiutilProgramV1||signal!==control.signal)throw Error("Exact owned Darwin staging command required");
    const create=nativeImageSeededCreateArgumentsV1(request.filesystemBytes,request.image,request.seed);
    const grow=nativeImageSparseGrowArgumentsV1(request.filesystemBytes,request.image);
    const output={maximumBytes:limits.informationMaximumBytes,maximumLines:limits.informationMaximumLines};
    if(same(args,create)){
     const seed=createNativeImageVolumeSilenceSeedV1();
     try{
      check();
      await captureOwnedCommandV1(program,nativeImageSeededCreateArgumentsV1(request.filesystemBytes,request.image,seed.directory),request.directory,{control,output});
     }finally{seed.dispose();}
    }else if(grow&&same(args,grow)){
     await captureOwnedCommandV1(program,grow,request.directory,{control,output});
    }else throw Error("Exact owned Darwin staging arguments required");
    check();
   },
   async pause(milliseconds,signal){check();if(signal!==control.signal)throw Error("Original Darwin staging signal required");await pause(milliseconds,undefined,{signal});check();}
  });
 }});
}
