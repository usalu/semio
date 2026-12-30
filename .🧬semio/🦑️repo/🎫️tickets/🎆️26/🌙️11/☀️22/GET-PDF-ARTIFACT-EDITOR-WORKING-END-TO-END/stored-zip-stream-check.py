from pathlib import Path
import json
import random
import re
import struct
import subprocess
import sys
import tempfile
import zipfile
import zlib

ticket = Path(__file__).parent
rows = json.loads((ticket / "stored-zip-stream-cases.json").read_text())
raw_zip = Path("🧰️framework/🔨️modules/🗜️deflate/🎒️zip/🦀️.rs").read_text()
table = re.search(r"^const CRC_TABLE[\s\S]+?^\};$", raw_zip, re.M)[0]
stream = (ticket / "stored-zip-stream.rs").read_text()
crc = """fn crc_update(crc: u32, bytes: &[u8]) -> u32 {
    bytes.iter().fold(crc, |crc, byte| CRC_TABLE[((crc ^ u32::from(*byte)) & 0xFF) as usize] ^ (crc >> 8))
}"""
driver = r'''
use std::io::Write;
use std::path::Path;

fn drains(writer: &mut StoredZipStream, target: &mut impl Write, chunk: usize, before: ZipPhase) {
    let untouched = writer.position();
    assert_eq!(writer.frame(&mut []).unwrap(), 0);
    assert_eq!(writer.position(), untouched);
    let mut buffer = vec![0; chunk];
    while writer.phase().unwrap() == before {
        let n = writer.frame(&mut buffer).unwrap();
        assert!(n > 0 && n <= chunk.min(FRAME_BYTES));
        target.write_all(&buffer[..n]).unwrap();
    }
}

fn produce(root: &Path, chunk: usize, rows: &[(&str, usize)]) {
    let mut out = std::fs::File::create(root.join(format!("stream-{chunk}.zip"))).unwrap();
    let mut writer = StoredZipStream::new(rows.len(), 134_217_728).unwrap();
    for &(name, requested) in rows {
        let data = std::fs::read(root.join(name)).unwrap();
        assert_eq!(data.len(), requested);
        writer.begin(name.to_owned()).unwrap();
        assert_eq!(writer.payload(&data, &mut [0;16]), Err(StreamError::WrongPhase));
        drains(&mut writer, &mut out, chunk, ZipPhase::Local);
        let mut read = 0;
        let mut buffer = vec![0; chunk];
        assert_eq!(writer.payload(&data, &mut []), Ok(0));
        while read < data.len() {
            let consumed = writer.payload(&data[read..], &mut buffer).unwrap();
            assert!(consumed > 0 && consumed <= chunk.min(FRAME_BYTES));
            out.write_all(&buffer[..consumed]).unwrap();
            read += consumed;
        }
        writer.end_entry().unwrap();
        drains(&mut writer, &mut out, chunk, ZipPhase::Descriptor);
    }
    writer.begin_directory().unwrap();
    if !rows.is_empty() { drains(&mut writer, &mut out, chunk, ZipPhase::Directory); }
    drains(&mut writer, &mut out, chunk, ZipPhase::End);
    assert_eq!(u64::from(writer.position()), out.metadata().unwrap().len());
    assert_eq!(writer.phase(), Ok(ZipPhase::Complete));
    assert_eq!(writer.frame(&mut [0;16]), Err(StreamError::WrongPhase));
}

fn main() {
    let root = std::env::args_os().nth(1).unwrap();
    let root = Path::new(&root);
    let rows = ROWS;
    for chunk in [1,7,256,4096,9000] { produce(root, chunk, rows); }
    produce(root, 2, &[]);

    let mut writer = StoredZipStream::new(1, 50).unwrap();
    assert_eq!(writer.begin_directory(), Err(StreamError::WrongPhase));
    let name = String::new();
    assert_eq!(writer.begin(name), Err((StreamError::Limit, String::new())));
    let mut buffer = [0;64];
    writer.begin("entry".to_owned()).unwrap();
    assert_eq!(writer.frame(&mut buffer), Ok(35));
    assert_eq!(writer.payload(&[11;16], &mut buffer), Err(StreamError::Limit));
    assert_eq!(writer.position(), 35);
    assert_eq!(writer.phase(), Err(StreamError::Limit));
    assert_eq!(writer.end_entry(), Err(StreamError::Limit));
    writer.cancel();
    assert_eq!(writer.phase(), Err(StreamError::Limit));
    let mut cancelled = StoredZipStream::new(1, 1024).unwrap();
    cancelled.begin("entry".to_owned()).unwrap();
    assert_eq!(cancelled.frame(&mut buffer), Ok(35));
    assert_eq!(cancelled.payload(&[1,2], &mut buffer), Ok(2));
    cancelled.cancel();
    assert_eq!(cancelled.payload(&[3], &mut buffer), Err(StreamError::Cancelled));
    assert_eq!(cancelled.position(), 37);
    assert_eq!(cancelled.phase(), Err(StreamError::Cancelled));
}
'''
row_list = ",".join("(" + json.dumps(row["name"],ensure_ascii=False) + "," + str(row["bytes"]) + ")" for row in rows)
driver = driver.replace("ROWS","&["+row_list+"]")
with tempfile.TemporaryDirectory(prefix="stored-zip-stream-", dir=ticket / "🗑️generated") as directory:
    work = Path(directory)
    source = work / "zip.rs"
    source.write_text("\n".join([stream,table,crc,driver]))
    for index,row in enumerate(rows):
        target = work / row["name"]
        target.parent.mkdir(parents=True,exist_ok=True)
        target.write_bytes(random.Random(index).randbytes(row["bytes"]))
    executable = work / ("stream.exe" if sys.platform=="win32" else "stream")
    rustc = ["rustup","run","nightly-2026-07-20","rustc","--edition=2021","-Awarnings",str(source)]
    subprocess.run(rustc+["-O","-o",str(executable)],check=True)
    subprocess.run([executable,str(work)],check=True)
    subprocess.run(rustc+["--target","wasm32-wasip2","--crate-type=lib","--emit=metadata","-o",str(work/"zip.rmeta")],check=True)
    reference = (work/"stream-1.zip").read_bytes()
    for chunk in [1,7,256,4096,9000,2]:
        path = work / f"stream-{chunk}.zip"
        payload = path.read_bytes()
        expected = [] if chunk==2 else rows
        if chunk!=2:
            assert payload == reference
        with zipfile.ZipFile(path) as archive:
            assert archive.testzip() is None
            assert archive.namelist() == [row["name"] for row in expected]
            for row in expected:
                part = archive.getinfo(row["name"])
                data = (work/row["name"]).read_bytes()
                assert archive.read(part) == data
                assert part.flag_bits & 8 and part.compress_type == zipfile.ZIP_STORED
                name_len, extra_len = struct.unpack_from("<HH",payload,part.header_offset+26)
                descriptor = part.header_offset+30+name_len+extra_len+part.file_size
                assert struct.unpack_from("<IIII",payload,descriptor)==(0x08074b50,zlib.crc32(data),len(data),len(data))
print("Five output budgets produced identical stored ZIP bytes; Python verified stored entries, descriptors, CRC, and empty ZIP")
