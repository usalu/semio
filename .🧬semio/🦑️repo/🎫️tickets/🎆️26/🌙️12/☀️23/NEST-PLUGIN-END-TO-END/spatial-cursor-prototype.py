from pathlib import Path
import random, sqlite3

source = next(Path("✏️s/🔌️plugins/🪺️nest/⚙️engine/🧊️spatial").glob("🫧*/🦀*")).read_text()
assert "sweep.sort_by(|&a, &b| self.bodies[a].bounds().min[0].total_cmp(&self.bodies[b].bounds().min[0]).then(a.cmp(&b)))" in source
assert "self.bodies[j].bounds().min[0] <= right" in source
assert "out.push((i.min(j), i.max(j), p))" in source

class Cursor:
    def __init__(self, rows, gap):
        self.rows, self.gap = tuple(rows), gap
        self.order = []
        self.scan = 0
        self.insert = None
        self.outer = self.inner = 0
        self.phase = "sort"
        self.out = []
    def step(self, budget):
        used = 0
        while used < budget and self.phase != "done":
            used += 1
            if self.phase == "sort":
                if self.scan == len(self.rows):
                    self.phase = "sweep"
                    continue
                if self.insert is None:
                    self.order.append(self.scan)
                    self.insert = self.scan
                elif self.insert > 0 and (self.rows[self.order[self.insert-1]][0], self.order[self.insert-1]) > (self.rows[self.order[self.insert]][0], self.order[self.insert]):
                    i = self.insert
                    self.order[i-1], self.order[i] = self.order[i], self.order[i-1]
                    self.insert -= 1
                else:
                    self.scan += 1
                    self.insert = None
            elif self.outer >= len(self.order):
                self.phase = "done"
            elif self.inner <= self.outer:
                self.inner = self.outer + 1
            elif self.inner >= len(self.order):
                self.outer += 1
                self.inner = self.outer
            else:
                i, j = self.order[self.outer], self.order[self.inner]
                if self.rows[j][0] > self.rows[i][1] + self.gap:
                    self.outer += 1
                    self.inner = self.outer
                else:
                    a,b=self.rows[i],self.rows[j]
                    overlap = max(0, min(a[1],b[1])-max(a[0],b[0])) * max(0, min(a[3],b[3])-max(a[2],b[2]))
                    if overlap: self.out.append((min(i,j),max(i,j),overlap))
                    self.inner += 1
        return used

def reference(rows,gap):
    order=sorted(range(len(rows)), key=lambda i:(rows[i][0],i))
    out=[]
    for k,i in enumerate(order):
        for j in order[k+1:]:
            if rows[j][0] > rows[i][1]+gap: break
            a,b=rows[i],rows[j]
            p=max(0,min(a[1],b[1])-max(a[0],b[0]))*max(0,min(a[3],b[3])-max(a[2],b[2]))
            if p: out.append((min(i,j),max(i,j),p))
    return out

rng=random.Random(631)
for count in (0,1,2,8,32):
    for trial in range(20):
        rows=[(x,x+w,y,y+h) for x,y,w,h in ((rng.randrange(6),rng.randrange(6),rng.randrange(1,4),rng.randrange(1,4)) for _ in range(count))]
        expected=reference(rows,0.25)
        with sqlite3.connect(":memory:") as db:
            db.execute("create table box(i integer, x real, r real, y real, t real)")
            db.executemany("insert into box values (?,?,?,?,?)",[(i,*row) for i,row in enumerate(rows)])
            oracle=db.execute("select a.i,b.i,(min(a.r,b.r)-max(a.x,b.x))*(min(a.t,b.t)-max(a.y,b.y)) from box a join box b on a.i<b.i where min(a.r,b.r)>max(a.x,b.x) and min(a.t,b.t)>max(a.y,b.y) order by a.i,b.i").fetchall()
        assert sorted(expected)==oracle
        for budget in (1,2,7,128):
            cursor=Cursor(rows,0.25)
            while cursor.phase!="done": assert 0<cursor.step(budget)<=budget
            assert cursor.out==expected
            cancelled=Cursor(rows,0.25);cancelled.step(1);del cancelled
print("PASS ordered sweep against extracted source shape and SQLite: 100 layouts, four budgets")
