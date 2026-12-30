const ts=require('typescript')
const fs=require('node:fs')
const assert=require('node:assert/strict')
const text=fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑\u200d🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/📞️extension-and-request-actors/🟦️.ts','utf8')
const source=ts.createSourceFile('actor.ts',text,ts.ScriptTarget.Latest,true)
let condition
function visit(node){
 if(ts.isIfStatement(node)&&node.thenStatement.getText(source).startsWith('throw new Error("wgpu-extension.idle-timer-unrouted-effect"')) condition=node.expression.getText(source)
 ts.forEachChild(node,visit)
}
visit(source)
assert(condition)
const test=new Function('result','retiredResponsesOnly','retired','return Boolean('+condition+')')
for (const row of require('./idle-presence.json')) {
 const result={effects:[],uiPatches:[],...row.turn}
 assert.equal(test(result,()=>true,{}),row.unrouted)
 assert.equal(test({...result,uiPatches:[{}]},()=>true,{}),true)
}
console.log('Idle presence and UI patch checks passed')
