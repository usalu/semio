import {readFileSync} from 'node:fs';import assert from 'node:assert/strict';
const file=process.argv[2];if(!file)throw Error('pass live paged-parent.rs');const s=readFileSync(file,'utf8');
for(const needle of ['receiver.demands(source, body.max(1))?', 'let body=grant.maximum_copy_bytes;', 'receiver.demands(source,body)?', 'retained_clone_grant_admits(grant,scope_demand)'])assert.ok(s.includes(needle),needle);
for(const [body,overhead] of [[4096,64],[1,8],[8192,128]]){const quote=body+overhead,returned=quote,advance=returned+overhead;assert.ok(advance>returned);console.log(JSON.stringify({body,overhead,quoted:quote,actual:advance,admitted:false}));}
console.log('counterfactual only: actual stage 24 lends the full intersected grant, not the quoted demand; see PAGED-PARENT-BODY-WITNESS-0217.md');
