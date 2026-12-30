import {readFile} from "node:fs/promises";
import {join, resolve} from "node:path";
import Ajv from "ajv";
import roster from "./release-cut-examples.json" with {type:"json"};

/** 🏛️ Validates all authored BESTEST models against the selected source cut's complete JSON schema. */
export async function releaseExampleFindings(root: string, readText: (path: string) => Promise<string> = path => readFile(path, "utf8")): Promise<string[]> {
  const findings: string[]=[];
  let validate;
  try {
    const schema=JSON.parse(await readText(resolve(root,roster.schema)));
    if (schema.$id !== roster.schemaId || schema.type !== "object" || !Array.isArray(schema.required) || !roster.requiredRootFields.every(field => schema.required.includes(field))) {
      return [`${roster.schema}: expected model schema identity and required root fields`];
    }
    validate=new Ajv({strict:false,allErrors:true}).compile(schema);
  } catch(error) {
    return [`${roster.schema}: schema cannot be loaded or compiled: ${String(error)}`];
  }
  for(const name of roster.examples) {
    const path=join(roster.directory,`🏛️bestest-${name}`,roster.file);
    try {
      const model=JSON.parse(await readText(resolve(root,path)));
      if(!validate(model)) for(const error of validate.errors ?? []) findings.push(`${path}: ${error.instancePath || "/"} ${error.message ?? error.keyword}${error.keyword === "required" ? ` (${error.params.missingProperty})` : ""}`);
    } catch(error) {findings.push(`${path}: fixture cannot be read or parsed: ${String(error)}`);}
  }
  return findings;
}

if(import.meta.main) {
  const root=resolve(process.argv[2]??".");
  const findings=await releaseExampleFindings(root);
  if(findings.length){console.error(findings.join("\n"));process.exitCode=1;}
  else console.log(`Ajv validated all ${roster.examples.length} BESTEST models in ${root}`);
}
