import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
const path="🧰️framework/🔨️modules/🎠️kernel/🎞️media-jobs/🦀️.rs";
const digest="c4946c719cc66822b6a1b10b3875d8fc6c9b256f5bfb15e1c23ed92b5973060d";
const once=(s:string,a:string,b:string)=>{assert.equal(s.split(a).length,2,"anchor "+a);return s.replace(a,b)};
export async function build(){let base=await readFile(path,"utf8");assert.equal(new Bun.CryptoHasher("sha256").update(base).digest("hex"),digest,"source changed");let candidate=once(base,'pub const IMPORT_ARGUMENT_TOTAL: &str = "total";','pub const IMPORT_ARGUMENT_TOTAL: &str = "total";\n\npub const IMPORT_ARGUMENT_FILE_SELECTION_NONCE: &str = "fileSelectionNonce";');candidate=once(candidate,'    fan_out: Option<(usize, usize)>,\n    chunk_count: usize,','    fan_out: Option<(usize, usize)>,\n    file_selection_nonce: Option<u64>,\n    chunk_count: usize,');candidate=once(candidate,'        let chunk_count = position(Some(count)).ok_or(ImportStagingRefusal::Envelope)?;',`        let mut nonce_fields = entries.iter().filter(|(name, _)| name == IMPORT_ARGUMENT_FILE_SELECTION_NONCE);
        let file_selection_nonce = match nonce_fields.next() {
            None => None,
            Some((_, DslValue::String(value))) if value.len() == 16 && value.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)) => Some(u64::from_str_radix(value, 16).map_err(|_| ImportStagingRefusal::Envelope)?),
            Some(_) => return Err(ImportStagingRefusal::Envelope),
        };
        if nonce_fields.next().is_some() { return Err(ImportStagingRefusal::Envelope); }
        let chunk_count = position(Some(count)).ok_or(ImportStagingRefusal::Envelope)?;`);candidate=once(candidate,'        if chunk_count == 1 {',`        if file_selection_nonce.is_some() && self.runs.iter().any(|run| run.file_selection_nonce == file_selection_nonce && (run.name != name || run.fan_out != fan_out || run.chunk_count != chunk_count)) {
            return Err(ImportStagingRefusal::Envelope);
        }
        if chunk_count == 1 {`);candidate=once(candidate,'run.name == name && run.fan_out == fan_out && run.chunk_count == chunk_count','run.name == name && run.fan_out == fan_out && run.chunk_count == chunk_count && run.file_selection_nonce == file_selection_nonce');assert.equal(candidate.split('ImportRun { name: name.to_string(), fan_out, chunk_count,').length,3);candidate=candidate.replaceAll('ImportRun { name: name.to_string(), fan_out, chunk_count,','ImportRun { name: name.to_string(), fan_out, file_selection_nonce, chunk_count,');return {base,candidate,path};}
if(import.meta.main){const {candidate,path}=await build();console.log(new Bun.CryptoHasher("sha256").update(candidate).digest("hex"),path,"in-memory candidate");}
