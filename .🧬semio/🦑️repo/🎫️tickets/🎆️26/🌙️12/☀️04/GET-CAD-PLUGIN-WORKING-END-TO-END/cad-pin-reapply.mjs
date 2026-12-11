const patches=[
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts",
    "import {buildPreparedDescriptorEmitterV1} from \"../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts\";",
    "import {buildPreparedDescriptorEmitterV1,verifyPreparedDescriptorEmitterV1} from \"../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🛠️emitter/🟦️.ts\";"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts",
    "const emitterSelection=descriptorEmitterPreparedSelectionV1(request.profile,emitterPin!==undefined,request.variant);",
    "const emitterSelection=descriptorEmitterPreparedSelectionV1(request.profile,emitterPin!==undefined&&!(request.variant===\"cad\"&&request.sourceCutDigest!==undefined),request.variant);"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/📸️prepared/🟦️.ts",
    "const selectedEmitterPin=emitterPin??(descriptorEmitterPreparedSelectionV1(request.profile,false,request.variant)?await buildPreparedDescriptorEmitterV1(workspace,invocation,cutControl,proof):undefined);",
    "const selectedEmitterPin=emitterPin!==undefined&&request.variant===\"cad\"&&request.sourceCutDigest!==undefined?await verifyPreparedDescriptorEmitterV1(workspace,invocation,cutControl,proof,emitterPin):emitterPin??(descriptorEmitterPreparedSelectionV1(request.profile,false,request.variant)?await buildPreparedDescriptorEmitterV1(workspace,invocation,cutControl,proof):undefined);"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🧬️schema/🔣️.json",
    "\"properties\": {\"variant\": {\"enum\": [\"generation3d\", \"raster\", \"stdio-xlsx\"]}}",
    "\"anyOf\": [{\"properties\": {\"variant\": {\"enum\": [\"generation3d\", \"raster\", \"stdio-xlsx\"]}}}, {\"required\": [\"variant\", \"sourceCutDigest\"], \"properties\": {\"variant\": {\"const\": \"cad\"}}}]"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts",
    "import {rootDevPlaygroundRequestV1} from \"../🌱️birth/📨️playground-request/🟦️.ts\";",
    "import {rootDevPlaygroundRequestV1,rootDevPlaygroundPreparedChildV1} from \"../🌱️birth/📨️playground-request/🟦️.ts\";"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts",
    "/** 🚸️ Runs the original request in the exact held copied overlay. */",
    "/** 📬️ Removes the parent-verified CAD emitter option from the held child request. */\nexport function preparedPlaygroundChildArgumentsV1(argv:readonly string[],hasDemand:boolean):readonly string[]{const child=rootDevPlaygroundPreparedChildV1(argv);if(child===undefined)return [...argv];if(!hasDemand)throw Error(\"Issued prepared CAD demand required\");return child;}\n\n/** 🚸️ Runs the original request in the exact held copied overlay. */"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/📸️cut/🟦️.ts",
    "const args=[join(overlay.root,\"📜️script.ts\"),...cutOwner.argv];",
    "const args=[join(overlay.root,\"📜️script.ts\"),...preparedPlaygroundChildArgumentsV1(cutOwner.argv,demand!==undefined)];"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📨️playground-request/🟦️.ts",
    "  return Object.freeze(request as PlaygroundServeRequestV1);\n}\n",
    "  return Object.freeze(request as PlaygroundServeRequestV1);\n}\n\n/** 🚸️ Derives only the parent-verified retained CAD child selection. */\nexport function rootDevPlaygroundPreparedChildV1(argv:readonly string[]):readonly string[]|undefined{const request=rootDevPlaygroundRequestV1(argv);if(!request)throw Error(\"Exact original playground request required\");if(request.variant!==\"cad\"||request.sourceCutDigest===undefined||request.publishedEmitter===undefined)return;const flag=schema.$defs.PlaygroundProtocol.const.publishedEmitterFlag,index=argv.indexOf(flag);if(index<0||argv[index+1]!==request.publishedEmitter)throw Error(\"Exact parent emitter selector required\");return Object.freeze([...argv.slice(0,index),...argv.slice(index+2)]);}\n"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts",
    "import { rootDevPlaygroundRequestV1 } from \"./📨️playground-request/🟦️.ts\";",
    "import { rootDevPlaygroundRequestV1,rootDevPlaygroundPreparedChildV1 } from \"./📨️playground-request/🟦️.ts\";"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts",
    "/** 🌱️ Declares exactly the root playground request as Native caller DATA without planning a build graph. */",
    "/** 🎟️ Declares only the exact stripped child of the original retained CAD request. */\nexport function rootDevPlaygroundChildCapabilitiesV1(capabilities:NativeBuildCallerCapabilitiesV1,argv:readonly string[]):NativeBuildCallerCapabilitiesV1{if(JSON.stringify(capabilities.arguments)!==JSON.stringify([\"repo\",...argv]))throw Error(\"Exact original playground capability required\");const child=rootDevPlaygroundPreparedChildV1(argv);return child===undefined?capabilities:Object.freeze({...capabilities,launches:Object.freeze([...capabilities.launches,Object.freeze([\"repo\",...child])])});}\n\n/** 🌱️ Declares exactly the root playground request as Native caller DATA without planning a build graph. */"
  ],
  [
    "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🟦️.ts",
    "  const launches = [...capabilities.launches, ...generated.map(child => [\"repo\", ...child])];",
    "  const declared=rootDevPlaygroundChildCapabilitiesV1(capabilities,argv);\n  const launches = [...declared.launches, ...generated.map(child => [\"repo\", ...child])];"
  ]
];
for(const [path,before,after] of patches){const current=await Bun.file(path).text();if(current.includes(after))continue;if(current.split(before).length!==2)throw Error("Unchanged unique patch context required: "+path);await Bun.write(path,current.replace(before,after));}
