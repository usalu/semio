import schema from "../🧬️schema/🔣️.json" with { type: "json" };
import { validateJsonSchemaSubset } from "../../../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";

/** 🌐️ Admits the Hub owner's exact default or selected-package request. */
export function rootDevHubRequestV1(argv: readonly string[]): Readonly<{url?: string; packages?: string; testPeople?: true; sourceCut?: true; sourceCutDigest?: string}> | null {
  const {prefix, packagesFlag, testPeopleFlag, sourceCutFlag} = schema.$defs.HubProtocol.const;
  if (!prefix.every((word, index) => argv[index] === word)) return null;
  const args = argv.slice(prefix.length);
  const cut = args.at(-1), sourceCut = cut === sourceCutFlag || cut?.startsWith(sourceCutFlag+"=");
  const sourceCutDigest = sourceCut && cut !== sourceCutFlag ? cut!.slice(sourceCutFlag.length+1) : undefined;
  if(sourceCut)args.pop();
  const testPeople = args.at(-1) === testPeopleFlag;
  if(testPeople)args.pop();
  let url: string | undefined, packages: string | undefined;
  if (args[0] !== undefined && args[0] !== packagesFlag) url = args.shift();
  if (args.length) {
    if (args.length !== 2 || args[0] !== packagesFlag) return null;
    packages = args[1];
  }
  const request = {...url === undefined ? {} : {url}, ...packages === undefined ? {} : {packages}, ...testPeople ? {testPeople:true as const} : {}, ...sourceCut ? {sourceCut:true as const} : {}, ...sourceCutDigest === undefined ? {} : {sourceCutDigest}};
  const loopback = url !== undefined && /^http:\/\/127\.0\.0\.1:[1-9][0-9]{0,4}\/?$/u.test(url);
  if(sourceCut&&!loopback || testPeople&&url!==undefined&&!loopback)return null;
  if (validateJsonSchemaSubset(schema.$defs.HubRequest, request).length) return null;
  if (url !== undefined) try { new URL(url); } catch { return null; }
  return Object.freeze(request);
}
