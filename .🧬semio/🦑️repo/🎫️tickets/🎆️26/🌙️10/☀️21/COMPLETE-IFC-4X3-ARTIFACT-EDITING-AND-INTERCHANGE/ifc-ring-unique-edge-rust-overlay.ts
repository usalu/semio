/** 🦀 Derives the matching native unique-edge verification without copying owner sources. */
export function uniqueRust(source:string){
 const old=`        for i in 0..triangles.len() { for j in i + 1..triangles.len() { for a in 0..3 { for b in 0..3 {
            (self.tick)()?;
            let (u, v, x, y) = (triangles[i][a], triangles[i][(a + 1) % 3], triangles[j][b], triangles[j][(b + 1) % 3]);
            if u == x || u == y || v == x || v == y { continue; }
            if intersects(self.p(u), self.p(v), self.p(x), self.p(y)) { return Err("polygon-triangles-overlap".into()); }
        } } } }`;
 const next=`        let mut edge_pairs = Vec::new();
        for &edge in edges.keys() { (self.tick)()?; edge_pairs.push(edge); }
        for i in 0..edge_pairs.len() { for j in i + 1..edge_pairs.len() {
            (self.tick)()?;
            let ((u, v), (x, y)) = (edge_pairs[i], edge_pairs[j]);
            if u == x || u == y || v == x || v == y { continue; }
            if intersects(self.p(u), self.p(v), self.p(x), self.p(y)) { return Err("polygon-triangles-overlap".into()); }
        } }`;
 if(source.split(old).length!==2)throw Error("Rust edge overlap anchor");return source.replace(old,next);
}
