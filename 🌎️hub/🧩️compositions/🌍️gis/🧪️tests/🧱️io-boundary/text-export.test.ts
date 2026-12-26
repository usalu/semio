import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {findWorkspaceRoot} from "@semio-tech/process/routing";
import fixture from "./text-export.json" with {type:"json"};
import schema from "./text-export.schema.json" with {type:"json"};

const repoRoot=findWorkspaceRoot(import.meta.dir);

test("each GIS artifact exposes its own advertised text export composer",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const python=Bun.which("python3")??Bun.which("python");if(!python)throw Error("Python oracle required");
 const script="import json,re,sys\nr=json.loads(sys.argv[1]);s=sys.stdin.read();entries=s.split('pub fn entries()',1)[1].split('//#endregion',1)[0]\nm=re.search(r'const EXPORT_TXT_DIALECT: Dialect = Dialect \\{ artifact_kind: \"([^\"]+)\", standard: StandardId\\(\"([^\"]+)\"\\), subset: SubsetId\\(\"\\*\"\\) \\}',s)\nprint(json.dumps(bool(m and list(m.groups())==[r['kind'],r['standard']] and re.search(r'ComposerEntry \\{ writes: EXPORT_TXT_DIALECT, reads: &\\['+r['domain']+r'_DIALECT\\], compose: compose_export_txt \\}',entries) and 'artifacts::txt::v_utf_8::any::serialize_bytes(&snapshot)' in s)))";
 for (const row of fixture.rows) {
  const source = readFileSync(join(repoRoot, row.owner), "utf8");
  const catalog = readFileSync(join(repoRoot, row.catalog), "utf8");
  const exportList = catalog.match(new RegExp(`\\b${row.catalogSymbol}\\b[^\\n]*\\n?\\s*([^\\n]*)`));
  expect(exportList?.[0], row.name).toContain('"stdio.txt"');
  if (row.catalog !== row.owner) {
   expect(source, row.name).toMatch(new RegExp(`pub fn export_stdio_kinds\\([^)]*\\)[^{]*\\{\\s*${row.catalogSymbol}\\s*\\}`));
  }
  const result = Bun.spawnSync([python, "-I", "-c", script, JSON.stringify(row)], {
   stdin: Buffer.from(source), stdout: "pipe", stderr: "pipe", timeout: 30_000,
  });
  expect(result.exitCode, result.stderr.toString()).toBe(0);
  expect(JSON.parse(result.stdout.toString()), row.name).toBe(true);
 }
});

test("the GIS artifact definitions authorize each text composition route",()=>{
 for(const row of fixture.rows){const definition=readFileSync(join(repoRoot,row.definition),"utf8");const artifact=row.name==="map"?"s.gis.gismap@1/*":"s.gis.gisterrain@1/*";const format="s.stdio.txt@utf-8/*";expect(definition,row.name).toContain(`"${Buffer.byteLength(artifact)}:${artifact}${Buffer.byteLength(format)}:${format}"`);}
});
