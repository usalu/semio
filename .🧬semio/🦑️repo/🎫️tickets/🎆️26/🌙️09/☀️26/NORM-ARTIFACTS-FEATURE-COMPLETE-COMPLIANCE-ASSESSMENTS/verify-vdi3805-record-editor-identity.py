# 🧪 Compile the live editor resolver against minimal host types and compare identity vectors with SQLite.
import json,sqlite3,subprocess,tempfile
from pathlib import Path
b=Path.cwd()/'✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any'
t=Path(__file__).parent
source=(b/'🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs').read_text()
fixture=json.loads((b/'🧪️tests/🧫️fixtures/🧬️mutations/🧾️change-product-records/✅apply/🔣️.identity-collision.json').read_text())
def extract(name):
 start=source.index('fn '+name+'(');i=source.index('{',start);depth=1
 for n in range(i+1,len(source)):
  depth+=(source[n]=='{')-(source[n]=='}')
  if depth==0:return source[start:n+1]
 raise ValueError(name)
program='''#![allow(dead_code,irrefutable_let_patterns)]
enum DslValue{String(String)}
struct Identity{article_number:String}struct Record{fields:Vec<String>}struct Product{id:String,identity:Identity,records:Vec<Record>}struct Catalog{products:Vec<Product>}struct Vdi3805Snapshot{catalog:Catalog}
mod change_product_records{pub struct ChangeProductRecords{pub id:String,pub record_index:usize,pub new_fields:Vec<String>}}enum Vdi3805Mutation{ChangeProductRecords(change_product_records::ChangeProductRecords)}
'''+extract('record_field_path')+extract('resolve_record_edit')+'''
fn main(){let doc=Vdi3805Snapshot{catalog:Catalog{products:vec![PRODUCTS]}};for id in [IDS]{let p=format!("catalog.products[id={}].records[0].fields[1]",id);let ok=resolve_record_edit(&doc,&p,&DslValue::String("changed".into())).unwrap().is_ok();println!("{}\\t{}",id,ok as u8)}let p="catalog.products[id=D].records[1].fields[0]";assert!(resolve_record_edit(&doc,p,&DslValue::String("710.52".into())).unwrap().is_ok());let p="catalog.products[id=D].records[0].fields[4]";assert!(resolve_record_edit(&doc,p,&DslValue::String("bad".into())).unwrap().is_err());}
'''
quote=lambda x:json.dumps(x,ensure_ascii=False)
products=','.join('Product{id:%s.into(),identity:Identity{article_number:%s.into()},records:vec![Record{fields:vec!["700".into(),"1".into()]}]}'%(quote(r['id']),quote(r['articleNumber'])) for r in fixture['products']);ids=','.join(quote(c['id']) for c in fixture['cases']);program=program.replace('PRODUCTS',products).replace('IDS',ids)
g=t/'🗑️generated';g.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='vdi-record-id-',dir=g) as work:
 p=Path(work);(p/'main.rs').write_text(program);subprocess.run(['rustc','--edition=2021',str(p/'main.rs'),'-o',str(p/'test')],check=True);actual=dict(line.split('\t') for line in subprocess.check_output([str(p/'test')],text=True).splitlines())
 db=sqlite3.connect(':memory:');db.execute('CREATE TABLE product(id TEXT,article TEXT)');db.executemany('INSERT INTO product VALUES(?,?)',[(r['id'],r['articleNumber']) for r in fixture['products']])
 for row in fixture['cases']:
  id=row['id'];result=db.execute('SELECT COUNT(*)=1 AND SUM(id=article)=1 AND (SELECT COUNT(*) FROM product WHERE article=?)=1 FROM product WHERE id=?',(id,id)).fetchone()[0]
  assert bool(result)==row['allowed']==bool(int(actual[id])),row
print(f'Actual resolver and SQLite agree on {len(fixture["cases"])} identity-collision vectors; append and nonsequential field guards passed')
