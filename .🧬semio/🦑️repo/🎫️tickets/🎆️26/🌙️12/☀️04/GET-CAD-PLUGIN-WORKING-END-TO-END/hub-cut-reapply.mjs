const patches=[
  [
    "🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts",
    "import {withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,verifyCheckoutSnapshotV1} from \"../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts\";",
    "import {withCheckoutSnapshotV1,withExistingCheckoutSnapshotV1,verifyCheckoutSnapshotV1} from \"../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts\";\nimport {HUB_CAD_RETAINED_DIGEST_ENV_V1,readHubCadRetainedDigestV1,withHubCadRetainedSnapshotV1} from \"./📸️retained/🟦️.ts\";"
  ],
  [
    "🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts",
    "      const run=async(sourceRoot?:string)=>{",
    "      const selectedDigest=readHubCadRetainedDigestV1(scope,process.env[HUB_CAD_RETAINED_DIGEST_ENV_V1]);\n      const run=async(sourceRoot?:string)=>{"
  ],
  [
    "🌎️hub/🧪️tests/🤝️two-client-document/📐️cad-authenticated-root/🏃️scenario.ts",
    "      return authority.sourceRoot===authority.repositoryRoot?withCheckoutSnapshotV1({workspace:authority.repositoryRoot,signal:phase.signal,omitGeneratedOutputLinks:true},useSnapshot):withExistingCheckoutSnapshotV1(authority.repositoryRoot,authority.sourceRoot,phase.signal,useSnapshot);",
    "      if(selectedDigest!==undefined)return withHubCadRetainedSnapshotV1(authority.repositoryRoot,authority.sourceRoot,selectedDigest,phase.signal,useSnapshot);\n      return authority.sourceRoot===authority.repositoryRoot?withCheckoutSnapshotV1({workspace:authority.repositoryRoot,signal:phase.signal,omitGeneratedOutputLinks:true},useSnapshot):withExistingCheckoutSnapshotV1(authority.repositoryRoot,authority.sourceRoot,phase.signal,useSnapshot);"
  ]
];
for(const [path,before,after] of patches){const current=await Bun.file(path).text();if(current.includes(after))continue;if(current.split(before).length!==2)throw Error("Unchanged unique patch context required: "+path);await Bun.write(path,current.replace(before,after));}
