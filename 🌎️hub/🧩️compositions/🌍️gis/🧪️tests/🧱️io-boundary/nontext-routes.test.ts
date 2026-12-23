import {test,expect} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {join} from "node:path";
import Ajv from "ajv";
import {findWorkspaceRoot} from "@semio-tech/process/routing";
import fixture from "./nontext-routes.json" with {type:"json"};
import schema from "./nontext-routes.schema.json" with {type:"json"};

const repoRoot=findWorkspaceRoot(import.meta.dir);

test("GIS non-text exports reach their owned Stdio dialect and capability",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const python=Bun.which("python3")??Bun.which("python");if(!python)throw Error("Python oracle required");
 const script="import json,sys\nr=json.loads(sys.argv[1]);artifact=('s.gis.gismap' if r['family']=='map' else 's.gis.gisterrain')+'@1/*';format=r['kind']+'@'+r['standard']+'/'+r['subset'];print(json.dumps(str(len(artifact.encode()))+':'+artifact+str(len(format.encode()))+':'+format))";
 const component=readFileSync(join(repoRoot,"🌎️hub/🧩️compositions/🌍️gis/🦀️.rs"),"utf8");
 expect(component).toContain("semio_s_artifact_gis_gismap_pdf_export::declaration()");expect(component).toContain("semio_s_artifact_gis_gisterrain::declaration()");
 for(const row of fixture.rows){
  const source=readFileSync(join(repoRoot,row.owner),"utf8"),definition=readFileSync(join(repoRoot,row.definition),"utf8"),domain=row.family==="map"?"GISMAP":"GISTERRAIN";
  const declaration=`const EXPORT_${row.suffix}_DIALECT: Dialect = Dialect { artifact_kind: "${row.kind}", standard: StandardId("${row.standard}"), subset: SubsetId("${row.subset}") };`;
  expect(existsSync(join(repoRoot,row.stdio)),row.suffix).toBe(true);
  expect(source,row.suffix).toContain(declaration);
  expect(source,row.suffix).toContain(`ComposerEntry { writes: EXPORT_${row.suffix}_DIALECT, reads: &[${domain}_DIALECT], compose: compose_export_${row.suffix.toLowerCase()} }`);
  expect(source,row.suffix).toContain(`dialect: EXPORT_${row.suffix}_DIALECT, payload: IoPayload::Binary(bytes)`);
  const p=Bun.spawnSync([python,"-I","-c",script,JSON.stringify(row)],{stdout:"pipe",stderr:"pipe",timeout:30_000});expect(p.exitCode,p.stderr.toString()).toBe(0);expect(definition,row.suffix).toContain(JSON.parse(p.stdout.toString()));
 }
});

test("GIS non-text imports select their exact Stdio dialect and decoder",()=>{
 for(const row of fixture.imports){const source=readFileSync(join(repoRoot,row.owner),"utf8");const declaration=`const DEP_${row.suffix}: Dialect = Dialect { artifact_kind: "${row.kind}", standard: StandardId("${row.standard}"), subset: SubsetId("${row.subset}") };`;expect(existsSync(join(repoRoot,row.stdio)),row.suffix).toBe(true);expect(source,row.suffix).toContain(declaration);
  if(row.family==="terrain"){expect(source,row.suffix).toContain(`source.dialect == DEP_${row.suffix}`);expect(source,row.suffix).toContain("import::deserializers::artifacts::json::v_rfc8259::any::deserialize_bytes(&bytes)");continue;}
  const imported={DWG:"dwg::v_ac1024::any as dwg",DXF:"dxf::v_r12::any as dxf",GEOJSON:"json::v_rfc8259::geojson",JSON:"json::v_rfc8259::any as json"}[row.suffix];
  expect(source,row.suffix).toContain("= match source.dialect {");
  expect(source,row.suffix).toMatch(new RegExp(`import::deserializers::artifacts::\\{[^;]*${imported}[,}]`));
  expect(source,row.suffix).toContain(`dialect if dialect == DEP_${row.suffix} => ${row.suffix.toLowerCase()}::deserialize_bytes,`);
 }
});
