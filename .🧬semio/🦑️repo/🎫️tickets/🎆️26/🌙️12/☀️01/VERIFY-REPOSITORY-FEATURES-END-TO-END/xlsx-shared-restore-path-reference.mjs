import { readFileSync, mkdirSync, writeFileSync } from 'node:fs'; import { fileURLToPath } from 'node:url';
import { JSDOM } from 'jsdom'; import { zipSync, unzipSync, strToU8, strFromU8 } from 'fflate'; import assert from 'node:assert/strict';
const base=new URL('./',import.meta.url), cases=JSON.parse(readFileSync(fileURLToPath(new URL('xlsx-shared-restore-path-cases.json',base)),'utf8')).cases;
const window=new JSDOM('').window, parser=new window.DOMParser(), serializer=new window.XMLSerializer();
const parse=xml=>{const doc=parser.parseFromString(xml,'application/xml'); assert.equal(doc.getElementsByTagName('parsererror').length,0);return doc};
const at=(root,path)=>path.reduce((node,index)=>{assert.ok(node.childNodes[index]);return node.childNodes[index]},root);
const find=(root,id)=>[...root.getElementsByTagName('*')].find(node=>node.getAttributeNS('urn:test','id')===id);
const position=(root,node)=>{const result=[];while(node!==root){const parent=node.parentNode;assert.ok(parent);result.unshift([...parent.childNodes].indexOf(node));node=parent}return result};
const copy=(doc,xml)=>doc.importNode(parse(xml).documentElement,true);
const records=[]; const list=parts=>parts.length?parts.join(','):'-';
for(const test of cases){
    const zip=zipSync({'xl/worksheets/sheet1.xml':strToU8(test.xml)}); const source=strFromU8(unzipSync(zip)['xl/worksheets/sheet1.xml']); assert.equal(source,test.xml);
    const cold=parse(source), root=cold.documentElement, parent=at(root,test.insertParent); const tracked=Object.fromEntries(Object.keys(test.paths).map(id=>[id,find(root,id)]));
    for(const [id,expected] of Object.entries(test.paths)){assert.ok(tracked[id]);assert.deepEqual(position(root,tracked[id]),expected.before,test.id+': before '+id)}
    const anchor=copy(cold,test.insertXml); parent.insertBefore(anchor,parent.childNodes[test.insertIndex]??null);
    if(test.unanchor){assert.equal(tracked[test.unanchor].getAttribute('r'),'C1');tracked[test.unanchor].removeAttribute('r');assert.equal(tracked[test.unanchor].hasAttribute('r'),false)}
    for(const [id,expected] of Object.entries(test.paths)){
        assert.deepEqual(position(root,tracked[id]),expected.after,test.id+': anchor shift '+id);
        const inversePath=[...test.insertParent,test.insertIndex,...(test.unanchor?[]:[0])];
        records.push([test.unanchor?'1':'0',list(inversePath),list(expected.before),list(expected.after)].join('\t'));
    }
    for(const [id,xml] of Object.entries(test.restore)){const old=tracked[id];old.parentNode.replaceChild(copy(cold,xml),old)}
    const batch=parse(source), batchRoot=batch.documentElement;
    for(const [id,xml] of Object.entries(test.restore)){const old=find(batchRoot,id);old.parentNode.replaceChild(copy(batch,xml),old)}
    const batchParent=at(batchRoot,test.insertParent);batchParent.insertBefore(copy(batch,test.insertXml),batchParent.childNodes[test.insertIndex]??null);
    assert.equal(serializer.serializeToString(root),serializer.serializeToString(batchRoot),test.id+': sequential vs original-path batch');
    for(const [id,expected] of Object.entries(test.paths)){assert.deepEqual(position(root,find(root,id)),expected.after,test.id+': restored '+id)}
    if(test.unanchor){const follower=find(root,test.unanchor);assert.equal(follower.getAttribute('r'),'C1');assert.equal(follower.textContent,'restored')}
    console.log('PASS '+test.id);
}
mkdirSync(fileURLToPath(new URL('🗑️generated/',base)),{recursive:true});writeFileSync(fileURLToPath(new URL('🗑️generated/shared-restore-paths.tsv',base)),records.join('\n')+'\n');
