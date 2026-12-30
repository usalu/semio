import assert from 'node:assert/strict';
import {DatabaseSync} from 'node:sqlite';
const db=new DatabaseSync(':memory:');
db.exec('create table node(path text primary key,parent text,slot integer,title text);');
const put=db.prepare('insert into node values(?,?,?,?)');
const nodes=Array.from({length:5000},(_,i)=>({path:String(i),parent:'',slot:i,title:i%2?'Duplicate':'Duplicate',children:[]}));
for(const n of nodes)put.run(n.path,n.parent,n.slot,n.title);
for(let i=0;i<80;i++){let n={path:'4096.'+i,parent:'4096',slot:i,title:'Nested duplicate',children:[]};nodes[4096].children.push(n);put.run(n.path,n.parent,n.slot,n.title);}
const seek=db.prepare('select path,title from node where parent=? order by slot limit ? offset ?');
for(const [parent,offset,limit] of [['',0,20],['',4090,20],['',4980,20],['4096',0,20],['4096',60,20]]){let list=parent?nodes[4096].children:nodes;let got=list.slice(offset,offset+limit).map(({path,title})=>({path,title}));let ref=seek.all(parent,limit,offset).map(({path,title})=>({path,title}));assert.deepEqual(got,ref);}
const target=(row)=>'o:'+row.path;let one=nodes[4096], two=nodes[4097];assert.equal(one.title,two.title);assert.notEqual(target(one),target(two));assert.equal(target(one.children[79]),'o:4096.79');
assert.deepEqual({root:nodes.length,branch:one.children.length,first:nodes[0].path,last:nodes.at(-1).path},{root:5000,branch:80,first:'0',last:'4999'});
db.close();console.log('5 branch windows agree with SQLite; duplicate-title targets remain distinct');
