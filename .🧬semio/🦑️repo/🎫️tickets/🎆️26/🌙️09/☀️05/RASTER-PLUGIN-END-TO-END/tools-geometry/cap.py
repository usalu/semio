import pathlib,difflib,sys,hashlib,json,os,glob
os.chdir('/private/tmp/l2n')
F='🧰️framework/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=done[rel][0] if rel in done else f.read_text(encoding='utf-8'); new=done[rel][1] if rel in done else old
    for a,b,*n in pairs:
        count=n[0] if n else 1
        assert new.count(a)==count,(rel[-60:],a[:70],new.count(a))
        new=new.replace(a,b)
    done[rel]=(old,new)
M=F+'🔨️modules/'
I=M+'📡️replication/📡️wire/🎮️command/📥️ingress/'
S=F+'🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/'
edit(M+'⏱️trace/🧮️memory/🦀️.rs',[('pub const GUEST_HOST_ANSWER_CEILING_BYTES: usize = 8_388_608;\n','''pub const GUEST_HOST_ANSWER_CEILING_BYTES: usize = 8_388_608;

/// 🗃️ Largest ASSEMBLED command that carries a whole document archive into a guest: whatever may be saved can be
/// loaded, so it is the archive's ceiling plus its command header.
pub const DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES: usize = 80 * 1_024 * 1_024 + 65_536;
''')])
edit(M+'⏱️trace/🦀️.rs',[('GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES, GUEST_HOST_ANSWER_CEILING_BYTES,','DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES, GUEST_CONTIGUOUS_REQUEST_CEILING_BYTES, GUEST_HOST_ANSWER_CEILING_BYTES,')])
edit(S+'📦️archive/🧬️schema/🦀️.rs',[('pub const DOCUMENT_ARCHIVE_MAXIMUM_BYTES: usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES + 16 * 1_024 * 1_024;\n',
 'pub const DOCUMENT_ARCHIVE_MAXIMUM_BYTES: usize = semio_framework_replication_ids::EDIT_MAXIMUM_BYTES + 16 * 1_024 * 1_024;\nconst _: () = assert!(DOCUMENT_ARCHIVE_MAXIMUM_BYTES < semio_framework_replication_command_ingress::COMMAND_ARCHIVE_MAXIMUM_BYTES);\n')]) if False else None
edit(I+'🦀️.rs',[('pub const COMMAND_BATCH_MAXIMUM_ITEMS: usize = 64;\n','''/// 🗃️ Largest assembled command of a kind that carries a document archive.
pub const COMMAND_ARCHIVE_MAXIMUM_BYTES: usize = semio_framework_trace::DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES;
/// 📃️ Pages that archive ceiling occupies.
pub const COMMAND_ARCHIVE_MAXIMUM_PAGES: usize = COMMAND_ARCHIVE_MAXIMUM_BYTES / COMMAND_PAGE_MAXIMUM_BYTES;

/// 🚦️ Largest assembled command of `kind`: only loading (32) and merging (43) a document archive exceed the answer budget.
pub const fn command_maximum_bytes(kind: u8) -> usize {
    if kind == 32 || kind == 43 {
        COMMAND_ARCHIVE_MAXIMUM_BYTES
    } else {
        COMMAND_MAXIMUM_BYTES
    }
}

/// 📃️ Pages a command of `kind` may occupy.
pub const fn command_maximum_pages(kind: u8) -> usize {
    command_maximum_bytes(kind) / COMMAND_PAGE_MAXIMUM_BYTES
}
pub const COMMAND_BATCH_MAXIMUM_ITEMS: usize = 64;
''')])
P=I+'🗃️page-set-and-reader-behavior/🦀️.rs'
edit(P,[('declared>COMMAND_MAXIMUM_PAGES','declared>COMMAND_ARCHIVE_MAXIMUM_PAGES'),('declared > COMMAND_MAXIMUM_PAGES','declared > COMMAND_ARCHIVE_MAXIMUM_PAGES'),
 ('*total<=COMMAND_MAXIMUM_BYTES','*total<=COMMAND_ARCHIVE_MAXIMUM_BYTES'),('pages.len() > COMMAND_MAXIMUM_PAGES {','pages.len() > COMMAND_ARCHIVE_MAXIMUM_PAGES {')])
edit(P,[('        Ok(Self { pages: pages.pages, byte_len: pages.byte_len, kind, metadata: 0, item_count: 0 })','''        if pages.byte_len > command_maximum_bytes(kind) {
            return Err((semio_framework_diagnostic::Fault::new(semio_framework_diagnostic::FaultOrigin::Framework, semio_framework_diagnostic::FaultCode::new("plugin.command-page-count"), "command of this kind exceeds its byte ceiling"), pages));
        }
        Ok(Self { pages: pages.pages, byte_len: pages.byte_len, kind, metadata: 0, item_count: 0 })''')])
edit(I+'📨️envelope-and-rejection-behavior/🦀️.rs',[('Some(pages) if pages <= COMMAND_MAXIMUM_PAGES => pages','Some(pages) if pages <= command_maximum_pages(command.command.kind) => pages'),('Some(bytes) if bytes <= COMMAND_MAXIMUM_BYTES => bytes','Some(bytes) if bytes <= command_maximum_bytes(command.command.kind) => bytes')])
edit(I+'🎟️source-reader/🦀️.rs',[('length,COMMAND_MAXIMUM_BYTES,grant,work)','length,COMMAND_ARCHIVE_MAXIMUM_BYTES,grant,work)'),('length>COMMAND_MAXIMUM_BYTES||','length>COMMAND_ARCHIVE_MAXIMUM_BYTES||')])
T=glob.glob(F+'**/⌨️command-ingress-turn/🦀️.rs',recursive=True)[0]
edit(T,[('cursor.page_count as usize > semio_framework::kernel::COMMAND_MAXIMUM_PAGES','cursor.page_count as usize > semio_framework::kernel::command_maximum_pages(cursor.kind)')])
edit(M+'🎠️kernel/🦀️.rs',[('    FixedCommandPage, CommandPageSet, PagedCommand,','    command_maximum_bytes, command_maximum_pages, COMMAND_ARCHIVE_MAXIMUM_BYTES, COMMAND_ARCHIVE_MAXIMUM_PAGES, FixedCommandPage, CommandPageSet, PagedCommand,')])
edit(S+'🧩️command-decode/📦️archive-decode/🦀️.rs',[('pub(super) const APP_COMMAND_FIELD_MAXIMUM_BYTES: usize = COMMAND_MAXIMUM_BYTES;','pub(super) const APP_COMMAND_FIELD_MAXIMUM_BYTES: usize = COMMAND_ARCHIVE_MAXIMUM_BYTES;')])
edit(M+'⏱️trace/🧮️memory/🟦️.ts',[('export const GUEST_HOST_ANSWER_CEILING_BYTES = 8_388_608;\n','export const GUEST_HOST_ANSWER_CEILING_BYTES = 8_388_608;\n/** 🗃️ Largest assembled command that carries a whole document archive; Rust twin `DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES`. */\nexport const DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES = 80 * 1_024 * 1_024 + 65_536;\n')])
W=M+'🎭️actor/📮️shard-client/📜️wire/🟦️.ts'
edit(W,[('import { GUEST_HOST_ANSWER_CEILING_BYTES }','import { DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES, GUEST_HOST_ANSWER_CEILING_BYTES }'),
 ('  if (pageCount > SHARD_COMMAND_MAXIMUM_PAGES) throw new Error(`command ingress exceeds ${SHARD_COMMAND_MAXIMUM_PAGES} pages`);','  const maximumPages = shardCommandMaximumPages(input.command[0]!);\n  if (pageCount > maximumPages) throw new Error(`command ingress exceeds ${maximumPages} pages`);'),
 ('export const SHARD_COMMAND_MAXIMUM_PAGES = GUEST_HOST_ANSWER_CEILING_BYTES / ACTOR_BYTE_PAGE_BYTES;\n','export const SHARD_COMMAND_MAXIMUM_PAGES = GUEST_HOST_ANSWER_CEILING_BYTES / ACTOR_BYTE_PAGE_BYTES;\n/** 🚦️ Pages a command of `kind` may occupy: only loading (32) and merging (43) a document archive exceed the answer budget. */\nexport const shardCommandMaximumPages = (kind: number): number => (kind === 32 || kind === 43 ? DOCUMENT_ARCHIVE_COMMAND_CEILING_BYTES / ACTOR_BYTE_PAGE_BYTES : SHARD_COMMAND_MAXIMUM_PAGES);\n')])
# law: shared vectors
L=M+'🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/'
MiB=1<<20
vec={"rows":[{"kind":k,"bytes":b,"admitted":a} for k,b,a in [(32,MiB,True),(32,32*MiB,True),(32,33*MiB,True),(32,60*MiB,True),(32,80*MiB,True),(32,80*MiB+65536,True),(32,80*MiB+65537,False),(43,60*MiB,True),(1,8*MiB,True),(1,8*MiB+1,False),(1,33*MiB,False)]]}
fx=L+'🗃️archive.json'; done[fx]=('',json.dumps(vec)+'\n')
ts=L+'🗃️archive.test.ts'
done[ts]=('','''/** 🧪️ The shared command-size vectors: a document archive up to its ceiling is admitted, every other command stays at the answer budget. */
import { expect, test } from "bun:test";
import { ACTOR_BYTE_PAGE_BYTES } from "../../../📃️page/🟦️.ts";
import { shardCommandMaximumPages } from "../../📜️wire/🟦️.ts";
import vectors from "./🗃️archive.json";

test("🗃️ whatever may be saved can be sent for loading", () => {
  for (const { kind, bytes, admitted } of vectors.rows) expect([kind, bytes, Math.ceil(bytes / ACTOR_BYTE_PAGE_BYTES) <= shardCommandMaximumPages(kind)]).toEqual([kind, bytes, admitted]);
});
''')
R=I+'🧪️tests/🔬️unit/🦀️.rs'
rs=pathlib.Path(R).read_text(encoding='utf-8')
done[R]=(rs,rs+'''
#[test]
fn whatever_may_be_saved_can_be_sent_for_loading() {
    let vectors: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages/🗃️archive.json")).unwrap();
    for row in vectors["rows"].as_array().unwrap() {
        let (kind, bytes) = (row["kind"].as_u64().unwrap() as u8, row["bytes"].as_u64().unwrap() as usize);
        assert_eq!(bytes.div_ceil(COMMAND_PAGE_MAXIMUM_BYTES) <= command_maximum_pages(kind), row["admitted"].as_bool().unwrap(), "{row}");
    }
}
''')
assert os.path.exists(os.path.normpath(os.path.join(os.path.dirname(R),"../../../../../../🎭️actor/📮️shard-client/🧪️tests/📥️command-ingress-pages"))),"fixture path"
diff=''
for rel,(old,new) in done.items():
    pathlib.Path(rel).write_text(new,encoding='utf-8')
    diff+=''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),('a/'+rel) if old else '/dev/null','b/'+rel))
t=pathlib.Path(sys.argv[1]); p=t/'archive-command-ceiling-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
print(len(done),'files')
