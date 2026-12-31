/** 🦀 Experimental native directional overlap checks with bounded broadphase. */
export function directedSeparatedRust(source:string){
 const a="let mut edges = BTreeMap::new();",b="let optimized = triangles.len() <= 2048;\n        let mut edges = BTreeMap::new();\n        let mut edge_rows: BTreeMap<(u32, u32), Vec<(u32, u32, usize)>> = BTreeMap::new();";
 const c="for &triangle in &triangles {",d="for (ordinal, &triangle) in triangles.iter().enumerate() {";
 const e="for i in 0..3 { *edges.entry(edge_key(triangle[i], triangle[(i + 1) % 3])).or_insert(0) += 1; }",f="for i in 0..3 { let (u, v) = (triangle[i], triangle[(i + 1) % 3]); let key = edge_key(u, v); if optimized { edge_rows.entry(key).or_default().push((u, v, ordinal)); } *edges.entry(key).or_insert(0) += 1; }";
 const old=`        for i in 0..triangles.len() { for j in i + 1..triangles.len() { for a in 0..3 { for b in 0..3 {
            (self.tick)()?;
            let (u, v, x, y) = (triangles[i][a], triangles[i][(a + 1) % 3], triangles[j][b], triangles[j][(b + 1) % 3]);
            if u == x || u == y || v == x || v == y { continue; }
            if intersects(self.p(u), self.p(v), self.p(x), self.p(y)) { return Err("polygon-triangles-overlap".into()); }
        } } } }`;
 const next=`        if optimized {
            let mut groups = Vec::new(); let mut boxes = Vec::new();
            for rows in edge_rows.values() {
                (self.tick)()?;
                let (u, v, _) = rows[0]; let a = self.p(u); let b = self.p(v);
                groups.push(rows); boxes.push([a[0].min(b[0]), a[1].min(b[1]), a[0].max(b[0]), a[1].max(b[1])]);
            }
            for i in 0..groups.len() { for j in i + 1..groups.len() {
                (self.tick)()?;
                let (u, v, _) = groups[i][0]; let (x, y, _) = groups[j][0];
                if u == x || u == y || v == x || v == y { continue; }
                let (a, b) = (boxes[i], boxes[j]); let margin = 16. * EPS;
                if a[2] < b[0] - margin || b[2] < a[0] - margin || a[3] < b[1] - margin || b[3] < a[1] - margin { continue; }
                for &a in groups[i] { for &b in groups[j] {
                    (self.tick)()?;
                    if a.2 == b.2 { continue; }
                    let (first, second) = if a.2 < b.2 { (a, b) } else { (b, a) };
                    if intersects(self.p(first.0), self.p(first.1), self.p(second.0), self.p(second.1)) { return Err("polygon-triangles-overlap".into()); }
                } }
            } }
        } else {
`+old+`
        }`;
 for(const [prior,replacement] of [[a,b],[c,d],[e,f],[old,next]]){if(source.split(prior).length!==2)throw Error("Rust directed bounds anchor");source=source.replace(prior,replacement)}return source;
}
