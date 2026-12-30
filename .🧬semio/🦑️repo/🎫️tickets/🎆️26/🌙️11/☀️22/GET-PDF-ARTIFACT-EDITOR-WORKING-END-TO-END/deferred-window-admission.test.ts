import {test,expect} from 'bun:test';
import {Database} from 'bun:sqlite';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
import {prepare,admit} from './deferred-window-admission-candidate.ts';
const {windowViewContext}=await import(pathToFileURL(resolve(process.cwd(),'🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts')).href);
const vectors=JSON.parse(readFileSync(new URL('./deferred-window-admission-vectors.json',import.meta.url),'utf8'));
test('original target survives focus change but not lifetime replacement',()=>{
 const db=new Database(':memory:');
 db.exec('create table owners(stage text, instance text, mount text, document text, window text, kind text, life text);create table roster(id text,kind text)');
 const put=db.query('insert into owners values(?,?,?,?,?,?,?)'),win=db.query('insert into roster values(?,?)');
 const sql=db.query(`select count(*) as n from owners c join owners b on b.stage='before' and b.instance=c.instance and b.mount=c.mount and b.document=c.document and b.window=c.window and b.kind=c.kind and b.life=c.life join owners g on g.stage='guest' and g.instance=c.instance and g.mount=c.mount and g.document=c.document and g.window=c.window and g.kind=c.kind and g.life=c.life where c.stage='captured' and length(c.life)>0 and (select count(*) from roster where id=c.window)=1 and exists(select 1 from roster where id=c.window and kind=c.kind)`);
 const putOwner=(stage:string,o:any)=>{if(o)put.run(stage,o.instance,o.mount,o.document,o.window,o.kind,o.life)};
 for(const row of vectors.cases){
  db.exec('delete from owners;delete from roster');const owner=row.owner??vectors.owner;putOwner('captured',owner);putOwner('before',row.before);putOwner('guest',row.guest);for(const w of row.view.windowInstances)win.run(w.id,w.windowKindId);
  const projected=prepare(owner,row.before,row.view,windowViewContext);let scans=0;
  if(projected&&admit(owner,row.guest,projected,{windowInstanceId:owner.window,windowKindId:owner.kind})){scans++;expect(projected.windowId,row.name).toBe(owner.window);expect(projected.activeWindowKindId,row.name).toBe(owner.kind);expect(projected.activeUtilityId,row.name).toBe(row.view.activeUtilityByWindowId?.[owner.window]??undefined);}
  expect(scans,row.name).toBe(Number(row.expected));expect((sql.get() as {n:number}).n,row.name).toBe(Number(row.expected));
 }
 const owner=vectors.owner,row=vectors.cases[0],projected=prepare(owner,row.before,row.view,windowViewContext)!;
 expect(admit(owner,owner,projected,{windowInstanceId:'other',windowKindId:owner.kind})).toBe(false);
 expect(admit(owner,owner,{...projected,activeUtilityId:'wrong'},{windowInstanceId:owner.window,windowKindId:owner.kind})).toBe(false);
 db.close();
});
test('admission anchors are actual current actor and partition sources',()=>{
 const read=(p:string)=>readFileSync(resolve(process.cwd(),p),'utf8');
 const guest=read('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/🔌️reactor-app/🛠️runtime-helpers/🦀️.rs');
 const view=read('🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs');
 const capture=read('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/📥️admission/🦀️.rs');
 const partition=read('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🪟️window/🎚️config/📜️contract/📐️owner-contract-and-mutation/🦀️.rs');
 expect(guest).toContain('!view.is_bound_to(&address.window_instance_id, kind)');
 expect(view).toContain('self.active_utility_id.as_deref() == self.active_utility_by_window_id.get(window_id).and_then(Option::as_deref)');
 expect(capture).toContain('owner.metadata()?.view_state.clone().map(semio_plugin_decl_emission::ViewLease::new)');
 expect(partition).toContain('pub struct WindowConfigAuthorityIdentity(u64)');
});
