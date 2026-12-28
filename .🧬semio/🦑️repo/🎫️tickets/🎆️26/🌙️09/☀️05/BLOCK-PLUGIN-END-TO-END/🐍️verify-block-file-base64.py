"""🧪️ Verify Block's original base64 transport with Python's strict base64 oracle."""

import base64
import binascii
import json
from pathlib import Path
import subprocess
import sys
import tempfile

root = Path.cwd()
exchange = root / "✏️s/🔌️plugins/🧱️block/🔨️modules/🔀️exchange"
framework = root / "🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs"
fixture = json.loads((exchange / "🧪️tests/🧫️fixtures/🔣️upload.json").read_text())
source = f'#[path = "{framework}"] mod codec;\\n'
source += f'#[path = "{exchange / "🗂️file-base64/🦀️.rs"}"] mod file_base64;\\n'
source += f'#[path = "{root / "✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️retained-commands/📦️archive-upload/🎮️base64-turn/🦀️.rs"}"] mod browser_turn;\n'
source = source.replace("\\n", "\n")
source += """
#![allow(dead_code, unused_imports)]
extern crate self as semio_framework_io_base64;
extern crate self as semio_s_plugin_block_exchange;
extern crate self as semio_framework_value;
pub use codec::*;
pub struct RetainedCloneGrant { pub maximum_copy_bytes: usize, pub maximum_capacity_bytes: usize }
const IMPORT_FILE_BYTES:usize=4*1024*1024;
const IMPORT_PAYLOAD_BYTES:usize=IMPORT_FILE_BYTES.div_ceil(3)*4+256;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Refusal { TooLarge, Unreadable }
fn main() {
    let mut args=std::env::args_os().skip(1);
    let source=args.next().unwrap();
    let mut payload=std::fs::read_to_string(source).unwrap();
    if let Some(mode)=args.next() {
        let pointer=payload.as_ptr();
        let mut cursor=file_base64::take_zip_base64(&mut payload).unwrap().unwrap();
        assert!(payload.is_empty());
        let mut turns=0;
        let mut verified_reservation=false;
        loop {
            let allocation=cursor.next_capacity_byte_demand();
            if allocation>0 && !verified_reservation {
                let refused=RetainedCloneGrant{maximum_copy_bytes:3072,maximum_capacity_bytes:allocation-1};
                let (state,receipt)=browser_turn::advance(&mut cursor,8192,refused,&||false,&||false);
                assert_eq!(state,Ok(Base64DecodeState::Pending));
                assert_eq!(receipt,Base64DecodeReceipt::default());
                assert_eq!(cursor.output_capacity(),0);
                verified_reservation=true;
            }
            let pause=RetainedCloneGrant{maximum_copy_bytes:3072,maximum_capacity_bytes:allocation};
            let before=cursor.progress();
            let (pending,receipt)=browser_turn::advance(&mut cursor,8192,pause,&||true,&||false);
            assert_eq!(pending,Ok(Base64DecodeState::Pending));
            assert_eq!(receipt,Base64DecodeReceipt::default());
            assert_eq!(cursor.progress(),before);
            let grant=RetainedCloneGrant{maximum_copy_bytes:3072,maximum_capacity_bytes:allocation};
            let (state,receipt)=browser_turn::advance(&mut cursor,8192,grant,&||false,&||false);
            let state=state.unwrap();
            assert!(receipt.work_units<=8192 && receipt.copied_bytes<=3072 && receipt.allocated_capacity_bytes<=allocation);
            turns+=1;
            if state==Base64DecodeState::Complete { break; }
            assert!(cursor.completed_output().is_none());
            if mode=="cancel" && cursor.progress().phase==Base64Phase::Decode && cursor.progress().completed>0 {
                assert!(cursor.cancel());
                assert!(cursor.completed_output().is_none());
                let parts=cursor.into_parts();
                assert!(matches!(parts.outcome,Base64DecodeOutcome::Refused(Base64ControlError::Cancelled)));
                assert!(parts.output.as_ref().is_some_and(|bytes| !bytes.is_empty() && bytes.len()<IMPORT_FILE_BYTES));
                assert!(matches!(parts.input,Base64Input::OwnedText(text) if text.as_ptr()==pointer));
                return;
            }
        }
        assert!(mode=="staged" && turns>10 && verified_reservation);
        let output=cursor.completed_output().unwrap();
        let same=output.as_ptr();
        use std::io::Write;
        std::io::stdout().write_all(output).unwrap();
        let parts=cursor.into_parts();
        assert!(matches!(parts.input,Base64Input::OwnedText(text) if text.as_ptr()==pointer));
        assert!(matches!(parts.output,Some(raw) if raw.as_ptr()==same));
        return;
    }
    match file_base64::FileBase64::from_payload(&payload) {
        Ok(Some(file)) => match file.decode() {
            Ok(raw)=>{ use std::io::Write; std::io::stdout().write_all(&raw).unwrap(); },
            Err(error)=>{eprint!("{error:?}");std::process::exit(2);}
        },
        Ok(None)=>std::process::exit(3),
        Err(error)=>{eprint!("{error:?}");std::process::exit(2);}
    }
}
""".replace("#![allow(dead_code, unused_imports)]\n", "")
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as output:
    directory = Path(output)
    binary = directory / ("decode.exe" if sys.platform == "win32" else "decode")
    (directory / "driver.rs").write_text(source)
    subprocess.run(["rustc", "--edition=2024", "-Awarnings", str(directory / "driver.rs"), "-o", str(binary)], check=True)
    file = directory / "payload.txt"
    for row in fixture["base64Transport"]:
        payload = row["payload"]
        file.write_text(payload)
        result = subprocess.run([str(binary), str(file)], capture_output=True)
        if "decoded" in row:
            encoded = payload.split(",", 1)[1].strip()
            reference = base64.b64decode(encoded, validate=True)
            assert base64.b64encode(reference).decode() == encoded
            assert result.returncode == 0 and result.stdout == reference == bytes(row["decoded"]), row["id"]
        elif "plain" in row:
            assert result.returncode == 3, row["id"]
        else:
            try:
                encoded = payload.split(",", 1)[1].strip()
                reference = base64.b64decode(encoded, validate=True)
                assert base64.b64encode(reference).decode() != encoded
            except (binascii.Error, IndexError):
                pass
            assert result.returncode == 2 and result.stderr.decode() == row["refusal"], row["id"]
    for size in (4 * 1024 * 1024, 4 * 1024 * 1024 + 1):
        expected = b"PK\x03\x04" + (b"block" * (size // 5 + 1))[:size - 4]
        file.write_text("data:application/zip;base64," + base64.b64encode(expected).decode())
        result = subprocess.run([str(binary), str(file)], capture_output=True)
        if size == 4 * 1024 * 1024:
            assert result.returncode == 0 and result.stdout == expected
            staged = subprocess.run([str(binary), str(file), "staged"], capture_output=True)
            assert staged.returncode == 0 and staged.stdout == expected, staged.stderr
            cancelled = subprocess.run([str(binary), str(file), "cancel"], capture_output=True)
            assert cancelled.returncode == 0 and not cancelled.stdout, cancelled.stderr
        else:
            assert result.returncode == 2 and result.stderr == b"TooLarge" and not result.stdout
print(f'{len(fixture["base64Transport"])} transport cases and exact 4-MiB boundary passed')
