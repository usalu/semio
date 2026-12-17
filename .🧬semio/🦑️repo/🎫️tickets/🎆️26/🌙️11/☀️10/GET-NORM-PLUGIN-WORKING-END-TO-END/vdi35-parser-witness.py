from pathlib import Path
import hashlib, io, subprocess, urllib.request, zipfile

root = Path.cwd()
ticket = Path(__file__).parent
source = next((root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805').rglob('🚪️io/📝️text/📸️snapshot/🦀️.rs')).read_text()
family = next((root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805').rglob('📸️snapshot/🧾️record-families/🦀️.rs')).read_text()
parser = source[source.index('pub fn parse_native_text('):source.index('\n}\n}', source.index('pub fn parse_native_text(')) + 2]
bsn = family[family.index('impl BuildingSystemNumber {'):family.index('\n}', family.index('impl BuildingSystemNumber {')) + 2]
stubs = r'''
#![allow(dead_code,unused_variables)]
use std::io::Read;
#[derive(Debug)] enum NormError { IncompleteInput{field:String},InvalidValue{field:String,reason:String} }
#[derive(Default)] struct SecurityLimits{max_records:usize,max_field_length:usize}
impl SecurityLimits {fn validate_text(&self,_:&str)->Result<(),NormError>{Ok(())}}
struct BuildingSystemNumber{system_code:String,subsystem:String,sequence:u32}
#[derive(Clone)] struct RecordFamilyId(String);
#[derive(Default,Clone)] struct ExtensionBag;
struct NativeRecord{family:RecordFamilyId,fields:Vec<String>,extensions:ExtensionBag}
struct ProductIdentity{manufacturer_code:String,product_group:String,article_number:String}
struct SheetId(u16);
#[derive(Default)] struct GenericAttributes;
enum SheetAttributes{Generic(GenericAttributes)}
struct Configuration{id:String,attributes:SheetAttributes,geometry_ref:Option<String>,function_refs:Vec<String>}
struct CatalogueProduct{id:String,identity:ProductIdentity,title:(),sheet:SheetId,records:Vec<NativeRecord>,configuration:Configuration,accessories:Vec<()>,components:Vec<()>,extensions:ExtensionBag}
struct ManufacturerFile{header_version:String,manufacturer:String,building_system_number:BuildingSystemNumber,created:String,charset:String,record_count:u32,extensions:ExtensionBag}
struct ManufacturerCatalog{file:ManufacturerFile,products:Vec<CatalogueProduct>,extensions:ExtensionBag}
fn bilingual<A,B>(_:A,_:B){}
fn record_700_projects_title(_:SheetId)->bool{false}
fn attributes_from_records(_:SheetId,_:&[NativeRecord])->SheetAttributes{SheetAttributes::Generic(GenericAttributes)}
'''
# SheetId is copied in the real model.
stubs = stubs.replace('struct SheetId(u16);', '#[derive(Clone,Copy)] struct SheetId(u16);')
main = r'''
fn main(){let mut text=String::new();std::io::stdin().read_to_string(&mut text).unwrap();match parse_native_text(&text,SecurityLimits{max_records:100000,max_field_length:8192}){Ok(_)=>println!("accepted"),Err(e)=>println!("{:?}",e)}}
'''
generated = ticket / '🗑️generated'
generated.mkdir(exist_ok=True)
path = generated / 'vdi35-witness.rs'
binary = generated / 'vdi35-witness'
path.write_text(stubs + bsn + '\n' + parser + main)
subprocess.run(['repo','capacity','run','--memory=768','--cpu=1','--','repo','tools','exec','--light','rustup','--','run','stable','rustc','--crate-name','vdi35_witness',str(path),'-o',str(binary)],check=True)
url = 'https://cdn.trox.de/public/bca75fc07fdb544a/6aa8bd595b6f1a799d270c9bcb8389e0/vdi-3805-blatt-35-klappen-blenden-und-volumenstromregler.zip'
data = urllib.request.urlopen(url,timeout=30).read()
assert hashlib.sha256(data).hexdigest() == '055becf13aec133ced290384be27f5edfd2bce6ab869d2cea24f498b9ba2baa9'
member = zipfile.ZipFile(io.BytesIO(data)).read('PART35_TROX_200801_20111214.VDI')
print('member sha256',hashlib.sha256(member).hexdigest(),'bytes',len(member),'records',len(member.decode('latin1').splitlines())-1,flush=True)
result = subprocess.run(['repo','capacity','run','--memory=768','--cpu=1','--',str(binary)], input=member.decode('latin1'),text=True,capture_output=True,check=True)
print('actual parser with model stubs:',result.stdout.strip())
assert 'building_system_number' in result.stdout and 'expected SYS.SUB.NNN' in result.stdout
url = 'https://www.uponor.com/getmedia/2639edbc-d730-4e03-b786-b334450b7375/PART29-Uponor-DE-DEU-202007-20240319-KATALOG.zip?sitename=Germany'
data = urllib.request.urlopen(url,timeout=30).read()
assert hashlib.sha256(data).hexdigest() == 'b0c1135dc44fd1e42d702e99197bcb2f3bc4f3a0c338b6b88fe70ff912a0e6e2'
member = zipfile.ZipFile(io.BytesIO(data)).read('PART29_Uponor_DE_DEU_202007_20240319_KATALOG.vdi')
assert hashlib.sha256(member).hexdigest() == '29fe1ee684bbafe0434d6afa968619c6f3fafb5761576de0f1b72958247cc472'
header = member.decode('latin1').splitlines()[0]
assert header.startswith('010;29;202007;')
result = subprocess.run(['repo','capacity','run','--memory=768','--cpu=1','--',str(binary)], input=header,text=True,capture_output=True,check=True)
print('Uponor header parser:',result.stdout.strip())
assert 'building_system_number' in result.stdout and 'expected SYS.SUB.NNN' in result.stdout
