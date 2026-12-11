import {readFile,writeFile} from "node:fs/promises";
const file="/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🟦️.ts";
const changes=[
  [
    "export type CargoProvenanceCustodyV1 = Readonly<{ invocation: () => Readonly<{ port: CurrentPhysicalPortV1; settle: () => Promise<void> }>; recheck: () => Promise<void> }>;",
    "export type CargoProvenanceCustodyV1 = Readonly<{ invocation: () => Readonly<{ port: CurrentPhysicalPortV1; settle: () => Promise<void> }>; discovery?: () => Readonly<{ port: CurrentPhysicalPortV1; settle: () => Promise<void> }>; recheck: () => Promise<void> }>;"
  ],
  [
    "const custody=Object.freeze({ files, invocation: () => { if(owners.size>=captureSourceSchema.properties.maximumEntries.const)throw Error(\"Finite retained provenance invocation owners required\");const owner = new CurrentPhysicalOwnerV1(root, control(), files);owners.add(owner);return Object.freeze({ port: owner, settle: () => owner.recheckStructureContinuedV1(control()) }); }, recheck:",
    "const custody=Object.freeze({ files, invocation: () => { if(owners.size>=captureSourceSchema.properties.maximumEntries.const)throw Error(\"Finite retained provenance invocation owners required\");const owner = new CurrentPhysicalOwnerV1(root, control(), files);owners.add(owner);return Object.freeze({ port: owner, settle: () => owner.recheckStructureContinuedV1(control()) }); }, discovery: () => {const owner=new CurrentPhysicalOwnerV1(root,control(),files);return Object.freeze({port:owner,settle:()=>owner.recheckStructureContinuedV1(control())});}, recheck:"
  ],
  [
    "const lease = this.custody.invocation(), observe = this.observer(lease.port), physical = lease.port, policy = physical.control, path = observe.path;",
    "const lease = this.custody.invocation(), discovery = this.custody.discovery?.() ?? lease, observe = this.observer(lease.port), discover = discovery===lease ? observe : this.observer(discovery.port), physical = lease.port, policy = physical.control, path = observe.path;"
  ],
  [
    "const rows = await observe.entries(owner);\n            if (rows)",
    "const rows = await discover.entries(owner);\n            if (rows)"
  ],
  [
    "if ((await observe.kind(output)) !== \"directory\") continue;",
    "if ((await discover.kind(output)) !== \"directory\") continue;"
  ],
  [
    "await handle.close();\n      await lease.settle();",
    "await handle.close();\n      if(discovery!==lease)await discovery.settle();\n      await lease.settle();"
  ]
];
let source=await readFile(file,"utf8");
for(const [before,after] of changes){if(source.includes(after))continue;if(source.split(before).length!==2)throw Error("Ambiguous or missing roster anchor: "+before.slice(0,100));source=source.replace(before,after);}
await writeFile(file,source);
