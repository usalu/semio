import os,shutil
base="/private/tmp/claude-501/s/220557786835/scratchpad"
B="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/"
def edit(rel,pairs):
    d=os.path.join(base,"base",rel)
    if not os.path.exists(d): os.makedirs(os.path.dirname(d),exist_ok=True); shutil.copyfile(os.path.join(base,"copy",rel),d)
    p=os.path.join(base,"copy",rel); s=open(p).read()
    for old,new in pairs:
        assert s.count(old)==1,(rel,old[:80],s.count(old))
        s=s.replace(old,new)
    open(p,"w").write(s)
edit(B+"🔨️modules/🖼️images/🎞️controlled/🦀️.rs",[
('''                            let id = snapshot.images[index].id.as_bytes();
                            let mut name = [0; MAX_NAME];
''','''                            let id = snapshot.images[index].id.as_bytes();
                            if id.len() > MAX_NAME { return None; }
                            let mut name = [0; MAX_NAME];
'''),
])
W=B+"✏️editor/🖼️page/🪟️windows/🦀️.rs"
edit(W,[
('''struct PaintedCanvas {
    snapshot: PdfSnapshot,
''','''struct PaintedCanvas {
'''),
('''struct PagedCanvasMemo {
    painted: std::rc::Rc<PaintedCanvas>,
''','''struct PagedCanvasMemo {
    snapshot: std::rc::Rc<PdfSnapshot>,
    painted: std::rc::Rc<PaintedCanvas>,
'''),
('''PageLayout::of(&memo.view) == PageLayout::of(view) && memo.painted.snapshot == *snapshot)
        .map(|memo| (memo.painted.clone(), (memo.pages.window_id() == requests.window_id && memo.viewport == viewport && memo.view == still && memo.overlay == overlay).then(|| memo.pages.clone()))));
    let (painted, pages) = match painted {
        Some((painted, Some(pages))) => (painted, pages),
        retained => {
            let painted = retained.map(|(painted, _)| painted).unwrap_or_else(|| {''','''PageLayout::of(&memo.view) == PageLayout::of(view) && *memo.snapshot == *snapshot)
        .map(|memo| (memo.painted.clone(), memo.snapshot.clone(), (memo.pages.window_id() == requests.window_id && memo.viewport == viewport && memo.view == still && memo.overlay == overlay).then(|| memo.pages.clone()))));
    let (painted, pages) = match painted {
        Some((painted, _, Some(pages))) => (painted, pages),
        retained => {
            let held = retained.as_ref().map(|(_, held, _)| held.clone());
            let painted = retained.map(|(painted, ..)| painted).unwrap_or_else(|| {'''),
('''std::rc::Rc::new(PaintedCanvas { snapshot: snapshot.clone(), shown, selected: selected.to_vec(), locale, layers: paint.layers, description })''','''std::rc::Rc::new(PaintedCanvas { shown, selected: selected.to_vec(), locale, layers: paint.layers, description })'''),
('''            let memo = (pages.payload_bytes() >= min_bytes).then(|| PagedCanvasMemo { painted: painted.clone(), view: still, viewport, overlay, pages: pages.clone() });''','''            let memo = (pages.payload_bytes() >= min_bytes).then(|| PagedCanvasMemo { snapshot: held.unwrap_or_else(|| std::rc::Rc::new(snapshot.clone())), painted: painted.clone(), view: still, viewport, overlay, pages: pages.clone() });'''),
])
L=B+"✏️editor/🖼️page/🧪️tests/🔬️unit/📚️long-document/🦀️.rs"
edit(L,[
('''        println!("interaction pages''','''        let cloned = microseconds(20, || { std::hint::black_box(snapshot.clone()); });
        println!("interaction pages'''),
('''pageRequestUs={unretained:.0}");''','''pageRequestUs={unretained:.0} documentCloneUs={cloned:.0}");'''),
])
