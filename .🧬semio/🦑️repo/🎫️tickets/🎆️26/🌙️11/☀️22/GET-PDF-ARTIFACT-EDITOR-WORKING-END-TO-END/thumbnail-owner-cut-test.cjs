const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),Ajv=require('ajv'),{DatabaseSync}=require('node:sqlite');
const read=n=>JSON.parse(fs.readFileSync(path.join(__dirname,n)));const cases=read('thumbnail-owner-cut-cases.json');assert.ok(new Ajv().validate(read('thumbnail-owner-cut.schema.json'),cases));
for(const c of cases){
 const db=new DatabaseSync(':memory:');db.exec('create table e(seq integer, kind text, instance text, mount text, revision text, n integer)');const add=db.prepare('insert into e values(?,?,?,?,?,?)');
 let live={mount:'m1',revision:'r1',generation:0},roots=new Map(),captured=null,result=null;
 c.events.forEach((e,i)=>{const [kind,a,b,d,start,n]=e;add.run(i,kind,kind==='pick'?a:kind==='capture'?(a||'a'):null,kind==='pick'?b:(kind==='commit'||kind==='mount')?a:null,kind==='pick'?d:(kind==='commit'||kind==='mount')?b:null,kind==='pick'?n:null);
  if(kind==='pick'){assert.equal(b,live.mount);assert.equal(d,live.revision);roots.set(a,{mount:b,revision:d,generation:live.generation,count:n,root:i});}
  if(kind==='capture'){const instance=a||'a';captured=roots.has(instance)?{instance,root:roots.get(instance)}:null;}
  if(kind==='commit'||kind==='mount')live={mount:a,revision:b,generation:live.generation+1};
  if(kind==='apply')result=captured&&roots.get(captured.instance)===captured.root&&captured.root.mount===live.mount&&captured.root.revision===live.revision&&captured.root.generation===live.generation?captured.root.count:0;
 });
 const sql=String.raw`select coalesce((select p.n from e a join e c on c.seq=(select max(seq) from e where kind='capture' and seq<a.seq) join e p on p.seq=(select max(seq) from e where kind='pick' and instance=c.instance and seq<c.seq) where a.kind='apply' and not exists(select 1 from e x where x.seq>p.seq and x.seq<a.seq and (x.kind in ('commit','mount') or (x.kind='pick' and x.instance=p.instance)))),0) as n from e a where a.kind='apply'`;
 const oracle=db.prepare(sql).get().n;assert.equal(result,c.expected,c.id+' model');assert.equal(oracle,c.expected,c.id+' oracle');console.log(c.id+': '+result);db.close();
}
