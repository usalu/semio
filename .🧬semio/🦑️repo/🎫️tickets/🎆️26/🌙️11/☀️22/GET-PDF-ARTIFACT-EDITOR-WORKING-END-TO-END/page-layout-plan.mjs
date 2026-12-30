import assert from "node:assert/strict";
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
const sourcePath = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/📖️spread/🦀️.rs";
const source = readFileSync(sourcePath,"utf8");
const once = (left,right) => {const a=source.indexOf(left),b=source.indexOf(right,a);assert.ok(a>=0&&b>a);assert.equal(source.indexOf(left,a+1),-1);return {start:a,end:b,old:source.slice(a,b)}};
const replacements = [];
const first=once("pub fn page_rects(", "/// 📄️ The viewport of");
const walker=`fn walk_placements(count: usize, layout: PageLayout, size: impl Fn(usize) -> [f64; 2], mut emit: impl FnMut(usize, [f64; 4], bool)) {
    let cover = |row: &Range<usize>| layout.spread && layout.cover && row.start == 0;
    let mut spine: f64 = 0.0;
    let mut next = 0;
    while next < count {
        let row = row_of(next, count, layout);
        if layout.spread && !cover(&row) { spine = spine.max(size(row.start)[0]); }
        next = row.end;
    }
    let right_of_spine = if spine > 0.0 { spine + PAGE_GAP } else { 0.0 };
    let mut top = 0.0;
    next = 0;
    while next < count {
        let row = row_of(next, count, layout);
        for page in row.clone() {
            let [width, height] = size(page);
            let left = if !layout.spread { 0.0 } else if cover(&row) || page > row.start { right_of_spine } else { spine - width };
            emit(page, [left, top, width, height], page == row.start);
        }
        top += row.clone().map(|page| size(page)[1]).fold(0.0, f64::max) + PAGE_GAP;
        next = row.end;
    }
}

pub fn page_rects(sizes: &[[f64; 2]], layout: PageLayout) -> Vec<[f64; 4]> {
    let mut rects = Vec::with_capacity(sizes.len());
    walk_placements(sizes.len(), layout, |page| sizes[page], |_, rect, _| rects.push(rect));
    rects
}

`;
replacements.push({...first,new:walker});
const second=once("    pub fn arranged(snapshot:", "    pub fn layout(&self)");
const arrange=`    pub fn arranged(snapshot: &PdfSnapshot, layout: PageLayout) -> Self {
        let mut viewports = Vec::with_capacity(snapshot.pages.len());
        let mut order = RowOrder::new();
        walk_placements(snapshot.pages.len(), layout, |page| {
            let [_, _, width, height] = unplaced_viewport(&snapshot.pages[page]).clip_rect();
            [width, height]
        }, |page, [left, top, ..], row_start| {
            let viewport = unplaced_viewport(&snapshot.pages[page]).at(left, top);
            order.push(viewport.clip_rect(), row_start);
            viewports.push(viewport);
        });
        Self { layout, viewports, ordered_rows: order.valid }
    }

`;
replacements.push({...second,new:arrange});
const field="    viewports: Vec<PageViewport>,\n";assert.equal(source.split(field).length-1,1);
const fieldAt=source.indexOf(field)+field.length;
const tracker=`

struct RowOrder {
    valid: bool,
    previous_bottom: Option<f64>,
    row_bottom: f64,
    row_top: Option<f64>,
    previous_x: Option<(f64, f64)>,
}

impl RowOrder {
    fn new() -> Self {
        Self { valid: true, previous_bottom: None, row_bottom: f64::NEG_INFINITY, row_top: None, previous_x: None }
    }

    fn push(&mut self, [left, top, width, height]: [f64; 4], row_start: bool) {
        if !self.valid { return; }
        if row_start {
            if self.row_top.is_some() { self.previous_bottom = Some(self.row_bottom); }
            self.row_bottom = f64::NEG_INFINITY;
            self.row_top = None;
            self.previous_x = None;
        }
        let right = left + width;
        let bottom = top + height;
        if ![left, top, width, height, right, bottom].iter().all(|value| value.is_finite())
            || width <= 0.0 || height <= 0.0 || right <= left || bottom <= top
            || self.row_top.is_some_and(|expected| expected != top)
            || self.previous_bottom.is_some_and(|previous| top <= previous)
            || self.previous_x.is_some_and(|(first, last)| left <= last && right >= first) {
            self.valid = false;
            return;
        }
        self.row_top = Some(top);
        self.row_bottom = self.row_bottom.max(bottom);
        self.previous_x = Some((left, right));
    }
}
`;
const structEnd=source.indexOf("}\n\nimpl PageSheet",fieldAt)+2;assert.ok(structEnd>fieldAt);
replacements.push({start:fieldAt,end:fieldAt,old:"",new:"    ordered_rows: bool,\n"});
replacements.push({start:structEnd,end:structEnd,old:"",new:tracker});
const oldHit=`    pub fn page_at(&self, x: f64, y: f64) -> Option<usize> {
        self.viewports.iter().position(|viewport| viewport.contains(x, y))
    }
`;
assert.equal(source.split(oldHit).length-1,1);
const newHit=`    pub fn page_at(&self, x: f64, y: f64) -> Option<usize> {
        if !self.ordered_rows || !x.is_finite() || !y.is_finite() {
            return self.viewports.iter().position(|viewport| viewport.contains(x, y));
        }
        let end = self.viewports.partition_point(|viewport| viewport.clip_rect()[1] <= y);
        if end == 0 { return None; }
        let row = row_of(end - 1, self.viewports.len(), self.layout);
        self.viewports[row.clone()].iter().position(|viewport| viewport.contains(x, y)).map(|offset| row.start + offset)
    }
`;
const hit=source.indexOf(oldHit);replacements.push({start:hit,end:hit+oldHit.length,old:oldHit,new:newHit});
replacements.sort((a,b)=>a.start-b.start);
let previous=0, updated="";
for(const item of replacements){assert.ok(item.start>=previous);updated+=source.slice(previous,item.start)+item.new;previous=item.end}
updated+=source.slice(previous);
assert.equal((updated.match(/fn walk_placements/g)||[]).length,1);
assert.ok(updated.includes("order.push(viewport.clip_rect(), row_start)"));
const oldLines=source.split("\n"),newLines=updated.split("\n");
let firstLine=0;while(firstLine<oldLines.length&&oldLines[firstLine]===newLines[firstLine])firstLine++;
let suffix=0;while(suffix<oldLines.length-firstLine&&suffix<newLines.length-firstLine&&oldLines[oldLines.length-1-suffix]===newLines[newLines.length-1-suffix])suffix++;
const context=3,start=Math.max(0,firstLine-context),oldEnd=Math.min(oldLines.length,oldLines.length-suffix+context),newEnd=Math.min(newLines.length,newLines.length-suffix+context);
const before=oldLines.slice(start,firstLine),after=oldLines.slice(oldLines.length-suffix,oldEnd);
const removed=oldLines.slice(firstLine,oldLines.length-suffix),added=newLines.slice(firstLine,newLines.length-suffix);
const patch=["--- a/"+sourcePath,"+++ b/"+sourcePath,`@@ -${start+1},${oldEnd-start} +${start+1},${newEnd-start} @@`,...before.map(x=>" "+x),...removed.map(x=>"-"+x),...added.map(x=>"+"+x),...after.map(x=>" "+x),""].join("\n");
writeFileSync(join(dirname(fileURLToPath(import.meta.url)),"page-layout-candidate.patch"),patch);
console.log("Anchors verified; candidate patch written; production unchanged.");
