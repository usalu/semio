/** 🔬 Checks the exact component cursor against a SQLite recursive boundary walk. */
import * as assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {mkdir} from "node:fs/promises";
import {resolve} from "node:path";
const owner = resolve("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️transform/🕸️component-vertices/🦀️.rs");
const fixture = await Bun.file("✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🧲️transform/🧪️tests/🕸️component-boundaries.json").json();
const database = new Database(":memory:");
const rows = database.query(`with recursive walk(edge, step) as (
  select ?1, 0 union all select json_extract(?2, '$[' || edge || ']'), step + 1 from walk
  where step < json_array_length(?2) - 1
) select json_extract(?3, '$[' || edge || ']') as vertex from walk order by step`).all(fixture.face.start, JSON.stringify(fixture.face.next), JSON.stringify(fixture.face.vertices)) as {vertex:number}[];
database.close();
assert.deepEqual(rows.map(row => row.vertex), fixture.face.expected);
const testPath = resolve(import.meta.dir, "🗑️generated", "boundary-test.rs");
const binary = resolve(import.meta.dir, "🗑️generated", "boundary-test");
await mkdir(resolve(testPath, ".."),{recursive:true});
await Bun.write(testPath, `
extern crate self as semio_framework_3d;
pub mod mesh {
    #[derive(Debug, Copy, Clone, PartialEq)] pub struct EdgeId(pub u32);
    #[derive(Debug, Copy, Clone, PartialEq)] pub struct VertexId(pub u32);
    #[derive(Debug, Copy, Clone, PartialEq)] pub struct FaceId(pub u32);
    #[derive(Debug, PartialEq)] pub enum MeshKernelError { InvalidHandle }
    pub struct HalfedgeMesh { pub next: Vec<u32>, pub vertices: Vec<u32> }
    impl HalfedgeMesh {
        pub fn halfedge_count(&self) -> usize { self.next.len() }
        pub fn face_boundary(&self, face: FaceId) -> Result<(EdgeId,bool),MeshKernelError> {
            if face.0 == 0 { Ok((EdgeId(0), true)) } else { Err(MeshKernelError::InvalidHandle) }
        }
        pub fn boundary_corner(&self, edge: EdgeId) -> Result<(VertexId,EdgeId),MeshKernelError> {
            let at=edge.0 as usize;
            Ok((VertexId(*self.vertices.get(at).ok_or(MeshKernelError::InvalidHandle)?),EdgeId(self.next[at])))
        }
        pub fn edge_endpoints(&self, edge: EdgeId) -> Result<(VertexId,VertexId),MeshKernelError> {
            let (start,next)=self.boundary_corner(edge)?;
            Ok((start,self.boundary_corner(next)?.0))
        }
    }
}

#[path = "${owner}"] mod actual;
use mesh::*;
use actual::LowpolyComponentVertexCursor;

fn values(mesh: &HalfedgeMesh, kind: &str, component: u32) -> Vec<u32> {
    let mut cursor=LowpolyComponentVertexCursor::new(mesh, kind, component).unwrap();
    let mut result=Vec::new();
    while let Some(vertex)=cursor.next(mesh).unwrap() { result.push(vertex.0); }
    assert_eq!(cursor.next(mesh),Ok(None));
    result
}

fn main() {
    let mesh=HalfedgeMesh{next:vec!${JSON.stringify(fixture.face.next)},vertices:vec!${JSON.stringify(fixture.face.vertices)}};
    assert_eq!(values(&mesh,"face",0),vec!${JSON.stringify(fixture.face.expected)});
    assert_eq!(values(&mesh,"edge",${fixture.edge.start}),vec!${JSON.stringify(fixture.edge.expected)});
    assert_eq!(values(&mesh,"vertex",${fixture.vertex.id}),vec!${JSON.stringify(fixture.vertex.expected)});
    let missing=LowpolyComponentVertexCursor::new(&mesh,"face",1);
    assert!(matches!(missing,Err(MeshKernelError::InvalidHandle)));
    let corrupt=HalfedgeMesh{next:vec!${JSON.stringify(fixture.broken.next)},vertices:vec!${JSON.stringify(fixture.broken.vertices)}};
    let mut cursor=LowpolyComponentVertexCursor::new(&corrupt,"face",0).unwrap();
    assert_eq!(cursor.next(&corrupt),Ok(Some(VertexId(0))));
    assert_eq!(cursor.next(&corrupt),Ok(Some(VertexId(1))));
    assert_eq!(cursor.next(&corrupt),Err(MeshKernelError::InvalidHandle));
    assert_eq!(cursor.next(&corrupt),Ok(None));
}
`);
const compile = Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2024",testPath,"-o",binary],{stdout:"inherit",stderr:"inherit"});
if(compile.exitCode!==0)process.exit(compile.exitCode??1);
const result=Bun.spawnSync([binary],{stdout:"inherit",stderr:"inherit"});
assert.equal(result.exitCode,0);
console.log("Component boundary cursor matched SQLite and refused a malformed cycle.");
