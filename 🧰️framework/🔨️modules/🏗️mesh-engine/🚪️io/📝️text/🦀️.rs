//! 📝️ Mesh JSON and OBJ representation owners.
use crate::*;
use semio_framework_pack_json as json;

/// 🧲️ Encodes canonical polygon values at the native JSON boundary.
pub fn encode_polygon_mesh_source(source:&PolygonMeshSource)->String {json::from_dsl_value(&pack::value::ToValue::to_value(source)).to_string()}

#[path="🧵️obj-source/🦀️.rs"]
mod obj_source;
pub use obj_source::{ObjSourceCursor,polygon_mesh_source_from_obj};

#[path="📤️polygon-json/🦀️.rs"]
mod polygon_json;
pub use polygon_json::PolygonJsonExport;

#[path="🧵️polygon-source/🦀️.rs"]
mod polygon_source;
pub use polygon_source::{PolygonSourceGrant,PolygonSourcePreparation,PolygonSourceStep,parse_polygon_mesh_source};

/// 🎒️ Retained metadata cursor shared by mesh JSON and preview packing.
#[derive(Default,semio_framework_value_derive::RetireOwned)]
pub struct MeshMetadataCursor {
    metadata_section:u8,metadata_stage:u8,metadata_name:Option<String>,metadata_records:usize,metadata_value:usize,metadata_stack:Vec<MeshJsonTask>,
}
impl MeshMetadataCursor {
    /// 👣️ Appends one bounded metadata transition using borrowed canonical values.
    pub fn step(&mut self, attributes:&HistoryFoldIndex<String,MeshAttribute>,materials:&HistoryFoldIndex<String,pack::value::DslValue>,textures:&HistoryFoldIndex<String,MeshTexture>,references:Option<&ComponentReferenceTable>,corners:Option<&[u32]>,edges:Option<&[u32]>,output:&mut String)->Result<bool,String> {
        use std::ops::Bound::{Excluded,Unbounded};
        if attributes.len()>64 || materials.len()>10_000 || textures.len()>256 {return Err("mesh metadata declaration limit exceeded".into());}
        if references.is_some_and(|values|values.len()>3) {return Err("mesh component reference domain limit exceeded".into());}
        if self.metadata_section==4 {return Ok(true); }
        if self.metadata_stage==0 {
            let (field,empty)=match self.metadata_section {0=>("attributes",attributes.is_empty()),1=>("materials",materials.is_empty()),2=>("textures",textures.is_empty()),_=>("componentReferences",references.is_none_or(ComponentReferenceTable::is_empty))};
            if empty {self.metadata_section+=1;return Ok(false);}
            output.push_str(&format!("{}\"{field}\":{{",if output.ends_with('{') {""}else {","}));self.metadata_stage=1;self.metadata_name=None;self.metadata_records=0;
            return Ok(false);
        }
        if self.metadata_stage==1 {
            let bounds=self.metadata_name.as_ref().map_or((Unbounded,Unbounded),|name|(Excluded(name.clone()),Unbounded));
            let name=match self.metadata_section {0=>attributes.range(bounds).next().map(|(name,_)|name.clone()),1=>materials.range(bounds).next().map(|(name,_)|name.clone()),2=>textures.range(bounds).next().map(|(name,_)|name.clone()),_=>references.and_then(|values|values.iter().find(|(name,_)|self.metadata_name.as_ref().is_none_or(|previous|name>previous)).map(|(name,_)|name.clone()))};
            let Some(name)=name else {output.push('}');self.metadata_section+=1;self.metadata_stage=0;return Ok(false);};
            if name.is_empty() || name.chars().take(129).count()>128 {return Err("mesh metadata name limit exceeded".into());}
            if self.metadata_records>0 {output.push(',');}self.metadata_records+=1;
            output.push_str(&json::Value::from(name.as_str()).to_string());output.push(':');
            self.metadata_value=0;
            match self.metadata_section {
                0=>{
                    let attribute=attributes.get(&name).unwrap();
                    if attribute.values.len()>600_000 || attribute.domain_len()>600_000 {return Err("mesh metadata attribute capacity exceeded".into());}
                    let domain=match attribute.domain {MeshAttributeDomain::Vertex=>"vertex",MeshAttributeDomain::Corner=>"corner",MeshAttributeDomain::Face=>"face",MeshAttributeDomain::Edge=>"edge"};
                    let semantic=match attribute.semantic {MeshAttributeSemantic::Normal=>"normal",MeshAttributeSemantic::Uv=>"uv",MeshAttributeSemantic::Color=>"color",MeshAttributeSemantic::Material=>"material",MeshAttributeSemantic::Custom=>"custom"};
                    let interpolation=match attribute.interpolation {MeshAttributeInterpolation::Linear=>"linear",MeshAttributeInterpolation::Nearest=>"nearest",MeshAttributeInterpolation::Constant=>"constant"};
                    output.push_str(&format!("{{\"domain\":\"{domain}\",\"semantic\":\"{semantic}\",\"interpolation\":\"{interpolation}\",\"values\":["));
                },
                1=>self.metadata_stack.push(MeshJsonTask::Node(Vec::new())),
                2=>{
                    let texture=textures.get(&name).unwrap();
                    if texture.mime.is_empty() || texture.mime.chars().take(129).count()>128 || texture.bytes.len()>16_000_000 {return Err("mesh metadata texture capacity exceeded".into());}
                    output.push_str(&format!("{{\"mime\":{},\"bytes\":[",json::Value::from(texture.mime.as_str())));
                },
                _=>{
                    if !["face","edge","vertex"].contains(&name.as_str()) || references.unwrap().get(&name).unwrap().len()>600_000 {return Err("mesh component reference domain or capacity is invalid".into());}
                    output.push('[');
                },
            }
            self.metadata_name=Some(name);self.metadata_stage=2;return Ok(false);
        }
        let name=self.metadata_name.as_ref().unwrap();
        if self.metadata_section==3 {
            let labels=references.unwrap().get(name).unwrap();
            if let Some(label)=labels.get(self.metadata_value) {
                if !mesh_name_valid(label) {return Err("mesh component label limit exceeded".into());}
                if self.metadata_value>0 {output.push(',');}output.push_str(&json::Value::from(label.as_str()).to_string());self.metadata_value+=1;
            }else {output.push(']');self.metadata_stage=1;}
            return Ok(false);
        }
        if self.metadata_section==2 {
            let texture=textures.get(name).unwrap();
            if self.metadata_value<texture.bytes.len() {
                if self.metadata_value>0 {output.push(',');}output.push_str(&texture.bytes[self.metadata_value].to_string());self.metadata_value+=1;
            } else {output.push_str("]}");self.metadata_stage=1;}
            return Ok(false);
        }
        if self.metadata_section==0 {
            let attribute=attributes.get(name).unwrap();
            let remap=match attribute.domain {MeshAttributeDomain::Corner=>corners,MeshAttributeDomain::Edge=>edges,_=>None};
            if self.metadata_stage==2 {
                if self.metadata_value==attribute.values.len() {
                    output.push(']');self.metadata_value=0;
                    if attribute.indices.is_some() || match attribute.domain {MeshAttributeDomain::Corner=>corners.is_some(),MeshAttributeDomain::Edge=>edges.is_some(),_=>false} {output.push_str(",\"indices\":[");self.metadata_stage=3;}else {output.push('}');self.metadata_stage=1;}
                    return Ok(false);
                }
                if self.metadata_stack.is_empty() {if self.metadata_value>0 {output.push(',');}self.metadata_stack.push(MeshJsonTask::Node(Vec::new()));}
                mesh_json_step(&attribute.values[self.metadata_value],&mut self.metadata_stack,output)?;
                if self.metadata_stack.is_empty() {self.metadata_value+=1;}
            }else {
                if self.metadata_value==attribute.domain_len() {output.push_str("]}");self.metadata_stage=1;return Ok(false);}
                let source=match remap {Some(ids)=>*ids.get(self.metadata_value).ok_or("mesh metadata remap cardinality mismatch")? as usize,None=>self.metadata_value};
                let index=match &attribute.indices {Some(indices)=>*indices.get(source).ok_or("mesh metadata index cardinality mismatch")?,None=>source as u32};
                if index as usize>=attribute.values.len() {return Err("mesh metadata sample index out of range".into());}
                if self.metadata_value>0 {output.push(',');}output.push_str(&index.to_string());self.metadata_value+=1;
            }
        } else {
            mesh_json_step(materials.get(name).unwrap(),&mut self.metadata_stack,output)?;
            if self.metadata_stack.is_empty() {self.metadata_stage=1;}
        }
        Ok(false)
    }
}
#[derive(semio_framework_value_derive::RetireOwned)]
enum MeshJsonTask { Node(Vec<usize>),Array(Vec<usize>,usize),Object(Vec<usize>,usize),Text(Vec<usize>,usize,Option<usize>) }

fn mesh_json_node<'a>(root:&'a pack::value::DslValue,path:&[usize])->Result<&'a pack::value::DslValue,String> {
    let mut value=root;
    for index in path {value=match value {pack::value::DslValue::Array(values)=>values.get(*index),pack::value::DslValue::Object(values)=>values.get(*index).map(|(_,value)|value),_=>None}.ok_or_else(||String::from("mesh metadata cursor is invalid"))?;}
    Ok(value)
}

fn mesh_json_step(root:&pack::value::DslValue,stack:&mut Vec<MeshJsonTask>,output:&mut String)->Result<(),String> {
    use pack::value::DslValue;
    if stack.len()>256 {return Err(String::from("mesh metadata exceeds nesting limit"));}
    let task=stack.pop().ok_or_else(||String::from("mesh metadata cursor is retired"))?;
    match task {
        MeshJsonTask::Node(path)=>{
            if path.len()>64 {return Err(String::from("mesh metadata exceeds nesting limit"));}
            let value=mesh_json_node(root,&path)?;
            match value {
                DslValue::String(_)=>{output.push('"');stack.push(MeshJsonTask::Text(path,0,None));},
                DslValue::Array(_)|DslValue::Bytes(_)=>{output.push('[');stack.push(MeshJsonTask::Array(path,0));},
                DslValue::Object(_)=>{output.push('{');stack.push(MeshJsonTask::Object(path,0));},
                _=>{if value.as_f64().is_some_and(|value|!value.is_finite()) {return Err(String::from("mesh metadata number must be finite"));}output.push_str(&semio_framework_pack_json::from_dsl_value(value).to_string());},
            }
        },
        MeshJsonTask::Array(path,index)=>{
            let value=mesh_json_node(root,&path)?;
            let length=match value {DslValue::Array(values)=>values.len(),DslValue::Bytes(values)=>values.len(),_=>return Err(String::from("mesh metadata array cursor is invalid"))};
            if index==length {output.push(']');}
            else {
                if index>0 {output.push(',');}stack.push(MeshJsonTask::Array(path.clone(),index+1));
                if let DslValue::Bytes(values)=value {output.push_str(&values[index].to_string());}
                else {let mut child=path;child.push(index);stack.push(MeshJsonTask::Node(child));}
            }
        },
        MeshJsonTask::Object(path,index)=>{
            let values=mesh_json_node(root,&path)?.as_object().ok_or_else(||String::from("mesh metadata object cursor is invalid"))?;
            if index==values.len() {output.push('}');}
            else {
                if index>0 {output.push(',');}stack.push(MeshJsonTask::Object(path.clone(),index+1));
                let mut child=path.clone();child.push(index);stack.push(MeshJsonTask::Node(child));
                output.push('"');stack.push(MeshJsonTask::Text(path,0,Some(index)));
            }
        },
        MeshJsonTask::Text(path,offset,key)=>{
            let value=mesh_json_node(root,&path)?;
            let text=match key {Some(index)=>value.as_object().unwrap()[index].0.as_str(),None=>value.as_str().unwrap()};
            if offset==text.len() {output.push('"');if key.is_some() {output.push(':');}}
            else {
                let character=text[offset..].chars().next().unwrap();let encoded=semio_framework_pack_json::Value::from(character.to_string()).to_string();
                output.push_str(&encoded[1..encoded.len()-1]);stack.push(MeshJsonTask::Text(path,offset+character.len_utf8(),key));
            }
        },
    }
    Ok(())
}

//#region Obj
pub fn mesh_to_obj(mesh: &MeshData, object_name: &str) -> String {
    let mut out = String::new();
    ObjTextWriter::default().step(mesh, object_name, &mut out, usize::MAX);
    out
}

/// 📤️ Writes a bounded number of OBJ records per turn: the object name, positions, normals and triangles.
#[derive(Clone, Copy, Debug, Default)]
pub struct ObjTextWriter { record: usize }

impl ObjTextWriter {
    /// 👣️ Appends at most `maximum_records` records and tells whether the text is complete.
    pub fn step(&mut self, mesh: &MeshData, object_name: &str, out: &mut String, maximum_records: usize) -> bool {
        let positions = mesh.positions.as_chunks::<3>().0;
        let has_normals = mesh.normals.len() == mesh.positions.len();
        let normals = if has_normals { mesh.normals.as_chunks::<3>().0 } else { &[] };
        let triangles = mesh.indices.as_chunks::<3>().0;
        let total = 1 + positions.len() + normals.len() + triangles.len();
        let end = self.record.saturating_add(maximum_records).min(total);
        for record in self.record..end {
            if record == 0 {
                out.push_str(&format!("o {object_name}\n"));
            } else if let Some(chunk) = positions.get(record - 1) {
                out.push_str(&format!("v {} {} {}\n", chunk[0], chunk[1], chunk[2]));
            } else if let Some(chunk) = normals.get(record - 1 - positions.len()) {
                out.push_str(&format!("vn {} {} {}\n", chunk[0], chunk[1], chunk[2]));
            } else {
                let [a, b, c] = triangles[record - 1 - positions.len() - normals.len()].map(|index| index + 1);
                if has_normals {
                    out.push_str(&format!("f {a}//{a} {b}//{b} {c}//{c}\n"));
                } else {
                    out.push_str(&format!("f {a} {b} {c}\n"));
                }
            }
        }
        self.record = end;
        self.record == total
    }
}

/// 🔤️ Parses OBJ positions, face corners and normals into `MeshData`, triangulates faces and computes normals for corners without an
/// explicit normal. Faces are split exactly (see [`crate::face_triangulation`]): a face without area is dropped, a self-intersecting
/// one is refused.
pub fn mesh_from_obj(text: &str) -> Result<MeshData, String> {
    let mut reader = ObjTextReader::default();
    loop {
        if let Some(mesh) = reader.step(text, usize::MAX)? {
            return Ok(mesh);
        }
    }
}

/// 📥️ Parses a bounded number of OBJ lines or faces per turn; [`mesh_from_obj`] is its one-turn drain.
#[derive(Default)]
pub struct ObjTextReader {
    offset: usize,
    positions: Vec<f32>,
    normals: Vec<f32>,
    faces: Vec<Vec<(u32, Option<u32>)>>,
    vertex_count: usize,
    normal_count: usize,
    face: usize,
    indices: Vec<u32>,
    corner_normals: Option<Vec<Option<u32>>>,
}

impl ObjTextReader {
    /// 📈️ Bytes of text still unread, or faces still to split.
    pub fn remaining(&self, text: &str) -> usize {
        text.len().saturating_sub(self.offset) + self.faces.len().saturating_sub(self.face)
    }

    /// 👣️ Advances by at most `budget` lines or faces of the same `text`; answers the mesh once.
    pub fn step(&mut self, text: &str, budget: usize) -> Result<Option<MeshData>, String> {
        if self.offset < text.len() {
            for _ in 0..budget {
                let Some(line) = text[self.offset..].split_inclusive('\n').next() else { break };
                self.offset += line.len();
                self.read_line(line)?;
            }
            return Ok(None);
        }
        if self.face == 0 && self.faces.iter().flatten().any(|&(position, normal)| position as usize >= self.vertex_count || normal.is_some_and(|index| index as usize >= self.normal_count)) {
            return Err("obj: face index out of range".into());
        }
        let end = self.face.saturating_add(budget).min(self.faces.len());
        for number in self.face..end {
            let face = &self.faces[number];
            for triangle in obj_face_triangles(&self.positions, face).map_err(|refusal| format!("obj: face {}: {refusal}", number + 1))? {
                for (position, normal) in triangle.map(|corner| face[corner as usize]) {
                    if normal.is_some() && self.corner_normals.is_none() {
                        self.corner_normals = Some(vec![None; self.indices.len()]);
                    }
                    self.indices.push(position);
                    if let Some(corners) = &mut self.corner_normals {
                        corners.push(normal);
                    }
                }
            }
        }
        self.face = end;
        if self.face < self.faces.len() {
            return Ok(None);
        }
        self.finish().map(Some)
    }

    fn read_line(&mut self, line: &str) -> Result<(), String> {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') { return Ok(()); }
        let mut parts = line.split_whitespace();
        match parts.next() {
            Some("v") => {
                let coords: Vec<f32> = parts.filter_map(|value| value.parse().ok()).collect();
                if coords.len() < 3 { return Err("obj: malformed v line".into()); }
                self.positions.extend_from_slice(&coords[..3]);
                self.vertex_count += 1;
            }
            Some("vn") => {
                let coords: Vec<f32> = parts.filter_map(|value| value.parse().ok()).collect();
                if coords.len() < 3 { return Err("obj: malformed vn line".into()); }
                self.normals.extend_from_slice(&coords[..3]);
                self.normal_count += 1;
            }
            Some("f") => {
                let mut face = Vec::new();
                for token in parts {
                    let mut fields = token.split('/');
                    let raw: i64 = fields.next().ok_or_else(|| "obj: malformed face token".to_string())?.parse().map_err(|_| "obj: malformed face index".to_string())?;
                    let position = u32::try_from(obj_resolve_index(raw, self.vertex_count)?).map_err(|_| "obj: face index out of range".to_string())?;
                    let normal = fields.nth(1).filter(|value| !value.is_empty()).map(|value| {
                        let raw = value.parse().map_err(|_| "obj: malformed normal index".to_string())?;
                        u32::try_from(obj_resolve_index(raw, self.normal_count)?).map_err(|_| "obj: normal index out of range".to_string())
                    }).transpose()?;
                    face.push((position, normal));
                }
                if face.len() >= 3 { self.faces.push(face); }
            }
            _ => {}
        }
        Ok(())
    }

    fn finish(&mut self) -> Result<MeshData, String> {
        let mut mesh = MeshData { positions: std::mem::take(&mut self.positions), indices: std::mem::take(&mut self.indices), ..MeshData::default() };
        let Some(corner_normals) = self.corner_normals.take() else {
            mesh.compute_normals();
            return Ok(mesh);
        };
        let (normals, vertex_count) = (std::mem::take(&mut self.normals), self.vertex_count);
        let mut used = vec![false; vertex_count];
        let mut has_missing_normals = false;
        for (&position, normal) in mesh.indices.iter().zip(&corner_normals) {
            if normal.is_none() {
                used[position as usize] = true;
                has_missing_normals = true;
            }
        }
        if has_missing_normals {
            mesh.compute_normals();
        } else {
            mesh.normals = vec![0.0; vertex_count * 3];
        }
        let mut corners = std::collections::HashMap::new();
        for (slot, normal) in mesh.indices.iter_mut().zip(corner_normals) {
            let Some(normal) = normal else { continue; };
            let position = *slot as usize;
            let normal = normal as usize;
            let index = if let Some(&index) = corners.get(&(position, normal)) { index } else {
                let index = if used[position] {
                    let index = mesh.positions.len() / 3;
                    let point = [mesh.positions[position * 3], mesh.positions[position * 3 + 1], mesh.positions[position * 3 + 2]];
                    mesh.positions.extend_from_slice(&point);
                    mesh.normals.extend_from_slice(&[0.0; 3]);
                    index
                } else { used[position] = true; position };
                mesh.normals[index * 3..index * 3 + 3].copy_from_slice(&normals[normal * 3..normal * 3 + 3]);
                let index = u32::try_from(index).map_err(|_| "obj: too many vertices".to_string())?;
                corners.insert((position, normal), index);
                index
            };
            *slot = index;
        }
        Ok(mesh)
    }
}

fn obj_face_triangles(positions: &[f32], face: &[(u32, Option<u32>)]) -> Result<Vec<[u32; 3]>, TriangulationRefusal> {
    if face.len() == 3 { return Ok(vec![[0, 1, 2]]); }
    let corners: Vec<[f64; 3]> = face.iter().map(|&(position, _)| std::array::from_fn(|axis| f64::from(positions[position as usize * 3 + axis]))).collect();
    match face_triangulation::triangulate_face(&corners, &[]) {
        Err(TriangulationRefusal::Degenerate) => Ok(Vec::new()),
        triangles => triangles,
    }
}

fn obj_resolve_index(raw: i64, count: usize) -> Result<usize, String> {
    if raw > 0 {
        usize::try_from(raw - 1).map_err(|_| "obj: face index out of range".into())
    } else if raw < 0 {
        let index = count as i64 + raw;
        if index < 0 {
            Err("obj: negative vertex index out of range".into())
        } else {
            Ok(index as usize)
        }
    } else {
        Err("obj: zero vertex index".into())
    }
}
//#endregion Obj




#[cfg(test)]
#[path="🧪️tests/🧬️ownership/🦀️.rs"]
mod neutral_ownership_tests;
