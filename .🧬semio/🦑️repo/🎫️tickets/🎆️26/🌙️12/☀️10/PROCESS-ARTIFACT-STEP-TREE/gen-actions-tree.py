#!/usr/bin/env python3
"""🌳 Generates the process artifact step tree Chrome scenarios (English and German) that drive the tree and the viewport with trusted pointer and key input, reusing actions-lib.py through its absolute import."""
import importlib.util
import json
import os
import re
from pathlib import Path

TICKET = Path(__file__).resolve().parent
ROOT = TICKET.parents[6]
LIB = Path(os.environ.get("SEMIO_E2E_ACTIONS_LIB", "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️23/GET-PROCESS-WORKING-END-TO-END/actions-lib.py"))
TERMINOLOGY = ROOT / "✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗣️terminology/🦀️.rs"
SPEC = importlib.util.spec_from_file_location("semio_process_actions_lib", LIB)
lib = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(lib)
J = json.dumps


def terms():
    text = TERMINOLOGY.read_text(encoding="utf-8")
    return {key: (en, de) for key, en, de in re.findall(r'(\w+): native_en "([^"]+)", native_de "([^"]+)"', text)}


TERMS = terms()


def labels(lang):
    i = 0 if lang == "en" else 1
    return {
        "stock": TERMS["stock"][i],
        "cut": TERMS["cut"][i],
        "drill": TERMS["drill"][i],
        "attach": TERMS["attach"][i],
        "artifact": {"en": "Artifact", "de": "Artefakt"}[lang],  # TODO-LABEL: German tab label of the Artifact panel not verified
        "attachHere": TERMS["attach_here"][i],
        "disable": TERMS["disable"][i],
        "delete": TERMS["delete_step"][i],
        "component": TERMS["attachment"][i],
    }


# Tree rows: [role=treeitem] with aria-level/aria-selected and a [data-slot=tree-label] child (🌳️Tree/🍃️item). Viewport hover: .semio-world-3d-host[data-hover-paint-id], else data-selection-json hoverTarget (🌐️World3dHost). Dimmed rows: computed opacity < 1 from treeRowChromeShellClasses.
TREE = r"""{
rows(){return [...document.querySelectorAll('[role=treeitem]')]},
lvl(r){return Number(r.getAttribute('aria-level'))},
label(r){const l=r.querySelector('[data-slot=tree-label]');return window.__h.nm(l||r)},
named(r,word){const t=this.label(r);return t===word||t.startsWith(word+' ')},
stock(){return this.rows().find(r=>this.label(r)===window.__L.stock)},
kids(r){const rs=this.rows(),i=rs.indexOf(r),L=this.lvl(r),out=[];for(let j=i+1;j<rs.length&&this.lvl(rs[j])>L;j++)if(this.lvl(rs[j])===L+1)out.push(rs[j]);return out},
fresh(word,parent){const b=window.__base||{},seen={},f=new Set();for(const r of this.rows()){const t=this.label(r);seen[t]=(seen[t]||0)+1;if(seen[t]>(b[t]||0))f.add(r)}const pool=parent?this.kids(parent):this.rows();return pool.find(r=>f.has(r)&&this.named(r,word))},
cut(){return this.fresh(window.__L.cut,this.stock())},
pieces(){return this.kids(this.cut())},
menu(){return [...document.querySelectorAll('[role=menuitem]')]},
item(name){return this.menu().find(e=>e.innerText.trim()===name)},
move(el){const r=el.getBoundingClientRect(),x=Math.round(r.x+Math.min(40,r.width/2)),y=Math.round(r.y+r.height/2);return JSON.stringify([{type:'pointer',id:'mouse',parameters:{pointerType:'mouse'},actions:[{type:'pointerMove',x,y,duration:300}]}])},
hovered(){return this.rows().filter(r=>r.matches(':hover')).map(r=>this.label(r))},
viewportHover(){const host=document.querySelector('.semio-world-3d-host');if(!host)return null;const paint=host.getAttribute('data-hover-paint-id');if(paint)return paint;const sel=host.dataset.selectionJson?JSON.parse(host.dataset.selectionJson):{};return sel.hoverTarget??null},
dim(r){return Number(getComputedStyle(r).opacity)<1},
selected(r){return r.getAttribute('aria-selected')==='true'}
}"""

LANGUAGE_SWITCH = """const language=()=>document.querySelector('[role=combobox][id="framework.settings.language"]');if(!language()){const tab=h.tabBtn("Settings")||h.find("Settings");h.ok(tab,'missing Settings tab');tab.click()}const control=await h.until(language,20000,'language settings');control.click();const option=await h.until(()=>[...document.querySelectorAll('[role=option]')].find(o=>/^(German|Deutsch)$/.test(o.textContent.trim())),10000,'language option');option.click();await h.wait(1500);return h.nm(option)"""


def locate(expression, what):
    return "(async()=>{const h=window.__h,t=window.__t;const r=await h.until(()=>%s,15000,%s);return h.ptr(r)})()" % (expression, J(what))


def build(lang):
    lb = labels(lang)
    lib.S.clear()
    lib.wait()
    if lang == "de":
        lib.step("L0 choose German with the Settings language control", LANGUAGE_SWITCH, timeoutMs=60000)
    lib.step(
        "T0 tree helpers are installed, the Artifact panel is open and the existing steps are recorded",
        "window.__L=%s;window.__t=%s;await h.panel(window.__L.artifact);const b={};for(const r of window.__t.rows()){const t=window.__t.label(r);b[t]=(b[t]||0)+1}window.__base=b;return h.json({labels:window.__L,rows:Object.keys(b)})" % (J(lb), TREE),
        timeoutMs=60000,
    )
    lib.step(
        "T1 the tree shows the Stock row",
        "const s=await h.until(()=>window.__t.stock(),30000,'Stock row');return h.json({stock:window.__t.label(s),steps:window.__t.kids(s).length})",
    )
    lib.step("T2 right-click the Stock row", "return 'open piece menu'", pointer=locate("t.stock()", "Stock row"), button=2, settleMs=600)
    lib.step(
        "T3 the piece menu offers Cut, Drill and Attach",
        "const m=await h.until(()=>{const n=window.__t.menu().map(e=>e.innerText.trim());return n.length?n:null},8000,'piece menu');for(const w of [window.__L.cut,window.__L.drill,window.__L.attach])h.ok(m.includes(w),'piece menu lacks '+w+' in '+h.json(m));return h.json(m)",
    )
    lib.step("T4 choose Cut from the piece menu", "return 'cut'", pointer=locate("t.item(window.__L.cut)", "Cut menu item"), settleMs=800)
    lib.step(
        "T5 a Cut step row appears under Stock with two piece rows",
        "const c=await h.until(()=>window.__t.cut(),20000,'new Cut step row');const p=window.__t.kids(c);h.ok(p.length===2,'Cut produced '+p.length+' piece rows');return h.json({step:window.__t.label(c),pieces:p.map(e=>window.__t.label(e))})",
    )
    lib.step(
        "T6 hover piece 1 with a trusted pointer move",
        "return 'hover piece 1'",
        input="(async()=>window.__t.move(await window.__h.until(()=>window.__t.pieces()[0],15000,'piece 1')))()",
        settleMs=800,
    )
    lib.step(
        "T7 piece 1 is highlighted in the tree and in the viewport",
        "const p=window.__t.pieces()[0];h.ok(p.matches(':hover'),'piece 1 row is not hovered: '+h.json(window.__t.hovered()));const v=window.__t.viewportHover();h.ok(v!==null,'viewport highlight missing');window.__v1=v;return h.json({row:window.__t.label(p),viewport:v})",
        capture=True,
        minCanvasPixels=200,
    )
    lib.step(
        "T8 hover piece 2 with a trusted pointer move",
        "return 'hover piece 2'",
        input="(async()=>window.__t.move(await window.__h.until(()=>window.__t.pieces()[1],15000,'piece 2')))()",
        settleMs=800,
    )
    lib.step(
        "T9 the highlight moves from piece 1 to piece 2",
        "const [a,b]=window.__t.pieces();h.ok(b.matches(':hover')&&!a.matches(':hover'),'piece 2 row is not the only hovered row');const v=window.__t.viewportHover();h.ok(v!==null&&h.json(v)!==h.json(window.__v1),'viewport highlight did not move to piece 2');return h.json({viewport:v})",
        capture=True,
        minCanvasPixels=200,
    )
    lib.step("T10 right-click piece 2", "return 'open piece 2 menu'", pointer=locate("t.pieces()[1]", "piece 2 row"), button=2, settleMs=600)
    lib.step(
        "T11 the menu of piece 2 offers Drill",
        "const m=await h.until(()=>{const n=window.__t.menu().map(e=>e.innerText.trim());return n.includes(window.__L.drill)?n:null},8000,'Drill in piece menu');return h.json(m)",
    )
    lib.step("T12 choose Drill", "return 'drill'", pointer=locate("t.item(window.__L.drill)", "Drill menu item"), settleMs=800)
    lib.step(
        "T13 a Drill step row appears under piece 2 and yields a piece",
        "const d=await h.until(()=>window.__t.fresh(window.__L.drill,window.__t.pieces()[1]),20000,'new Drill step under piece 2');const out=window.__t.kids(d);h.ok(out.length>=1,'Drill produced no piece');return h.json({step:window.__t.label(d),pieces:out.length})",
    )
    lib.step("T14 left-click piece 1 to select it", "return 'select piece 1'", pointer=locate("t.pieces()[0]", "piece 1 row"), settleMs=500)
    lib.step(
        "T15 piece 1 is the only selected piece",
        "const [a,b]=window.__t.pieces();h.ok(window.__t.selected(a),'piece 1 is not selected');h.ok(!window.__t.selected(b),'piece 2 is still selected');return 'selected piece 1'",
    )
    lib.step("T16 right-click piece 1", "return 'open piece 1 menu'", pointer=locate("t.pieces()[0]", "piece 1 row"), button=2, settleMs=600)
    lib.step("T17 choose Attach here", "return 'attach'", pointer=locate("t.item(window.__L.attachHere)", "Attach here menu item"), settleMs=800)
    lib.step(
        "T18 an Attach step row appears under piece 1 with an attachment row and a piece row",
        "const a=await h.until(()=>window.__t.fresh(window.__L.attach,window.__t.pieces()[0]),20000,'new Attach step under piece 1');const k=window.__t.kids(a);h.ok(k.length>=2,'Attach needs an attachment and a piece row, found '+k.length);return h.json({step:window.__t.label(a),children:k.map(e=>window.__t.label(e))})",
    )
    lib.step("T19 right-click the Cut step row", "return 'open step menu'", pointer=locate("t.cut()", "Cut step row"), button=2, settleMs=600)
    lib.step(
        "T20 the step menu offers Disable",
        "const m=await h.until(()=>{const n=window.__t.menu().map(e=>e.innerText.trim());return n.includes(window.__L.disable)?n:null},8000,'Disable in step menu');return h.json(m)",
    )
    lib.step("T21 choose Disable", "return 'disable'", pointer=locate("t.item(window.__L.disable)", "Disable menu item"), settleMs=800)
    lib.step(
        "T22 the disabled Cut step is dimmed and passes one piece through",
        "const c=window.__t.cut();h.ok(window.__t.dim(c),'disabled Cut step is not dimmed');h.ok(window.__t.kids(c).length===1,'disabled Cut should pass one piece, found '+window.__t.kids(c).length);return 'dimmed'",
        capture=True,
        minCanvasPixels=200,
    )
    lib.step("T23 right-click the Cut step row again", "return 'open step menu'", pointer=locate("t.cut()", "Cut step row"), button=2, settleMs=600)
    lib.step(
        "T24 the step menu offers Delete Step",
        "const m=await h.until(()=>{const n=window.__t.menu().map(e=>e.innerText.trim());return n.includes(window.__L.delete)?n:null},8000,'Delete Step in step menu');return h.json(m)",
    )
    lib.step("T25 choose Delete Step", "return 'delete step'", pointer=locate("t.item(window.__L.delete)", "Delete Step menu item"), settleMs=1000)
    lib.step(
        "T26 deleting the Cut step rebinds Attach to Stock and removes the Drill subtree",
        "await h.until(()=>!window.__t.cut(),20000,'Cut removed');const s=window.__t.stock();h.ok(window.__t.fresh(window.__L.attach,s),'Attach was not rebound to Stock');h.ok(!window.__t.fresh(window.__L.drill),'Drill subtree survived the delete');return 'rebound'",
    )
    lib.step("K1 click the Stock row to focus the tree", "return 'focus stock'", pointer=locate("t.stock()", "Stock row"), settleMs=400)
    lib.step("K2 ArrowDown moves focus to the row below Stock", "return 'arrow down'", keys=["ArrowDown"], settleMs=300)
    lib.step(
        "K3 focus is on the row below Stock",
        "const rs=window.__t.rows(),a=document.activeElement,i=rs.indexOf(window.__t.stock());h.ok(a===rs[i+1],'focus is on '+(a&&window.__t.label(a))+' not the next row');return h.json({focus:window.__t.label(a)})",
    )
    lib.step("K4 click the Attach row to focus it", "return 'focus attach'", pointer=locate("t.fresh(window.__L.attach,t.stock())", "Attach row"), settleMs=400)
    lib.step("K5 ArrowRight expands the focused step row", "return 'expand'", keys=["ArrowRight"], settleMs=500)
    lib.step(
        "K6 the Attach row is expanded and keeps focus",
        "const a=window.__t.fresh(window.__L.attach,window.__t.stock());h.ok(a===document.activeElement,'Attach row lost focus');h.ok(a.getAttribute('aria-expanded')==='true','Attach row is not expanded');return 'expanded'",
    )
    lib.step("K7 ArrowLeft collapses the focused step row", "return 'collapse'", keys=["ArrowLeft"], settleMs=500)
    lib.step(
        "K8 the Attach row is collapsed and keeps focus",
        "const a=window.__t.fresh(window.__L.attach,window.__t.stock());h.ok(a===document.activeElement,'Attach row lost focus');h.ok(a.getAttribute('aria-expanded')==='false','Attach row is not collapsed');return 'collapsed'",
    )
    lib.step("K9 Shift+F10 opens the context menu of the focused row", "return 'shift f10'", keys=["Shift+F10"], settleMs=600)
    lib.step(
        "K10 the keyboard menu offers Disable",
        "const m=await h.until(()=>{const n=window.__t.menu().map(e=>e.innerText.trim());return n.includes(window.__L.disable)?n:null},8000,'keyboard step menu');return h.json(m)",
    )
    lib.step("K11 Escape closes the menu and keeps focus on the row", "return 'escape'", keys=["Escape"], settleMs=500)
    lib.step(
        "K12 the menu is closed and the Attach row has focus",
        "await h.until(()=>!window.__t.menu().length,8000,'menu closed');const a=window.__t.fresh(window.__L.attach,window.__t.stock());h.ok(a===document.activeElement,'focus did not return to the Attach row');return 'closed'",
        capture=True,
        minCanvasPixels=200,
    )


def main():
    for lang, name in (("en", "process-actions-tree.json"), ("de", "process-actions-tree-de.json")):
        build(lang)
        lib.save(str(TICKET / name))
        print(f"{name} steps={len(lib.S)}")


if __name__ == "__main__":
    main()
